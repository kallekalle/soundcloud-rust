mod policy;
mod rpc;
use std::{env,ffi::{c_char,CStr,CString},io::{Read,Write},os::unix::net::UnixStream,
          sync::{OnceLock,mpsc::{self,Sender}},time::Duration};
extern "C" { fn app_run(script:*const c_char,rules:*const c_char)->i32; }
fn rules()->String{
    let mut list=Vec::new();
    let mut add=|host:&str,path:&str| {
        let pattern=format!(r"^https?://([a-z0-9-]+[.])*{}{}",host.replace('.',"[.]"),path);
        list.push(format!(r#"{{"trigger":{{"url-filter":"{}"}},"action":{{"type":"block"}}}}"#,pattern));
    };
    for host in policy::HOSTS {add(host,"/")}
    for (host,path) in policy::PATHS {add(host,path)}
    format!("[{}]",list.join(","))
}
#[no_mangle]
unsafe extern "C" fn allowed(host:*const c_char)->bool {
    !host.is_null() && policy::trusted(CStr::from_ptr(host).to_str().unwrap_or(""))
}
fn connect()->Option<UnixStream>{
    for root in ["XDG_RUNTIME_DIR","TMPDIR","TMP","TEMP"].iter()
        .filter_map(env::var_os).map(std::path::PathBuf::from).chain([std::path::PathBuf::from("/tmp")]){
        for n in 0..10{
            if let Ok(mut sock)=UnixStream::connect(root.join(format!("discord-ipc-{n}"))){
                handshake(&mut sock)?;
                return Some(sock);
            }
        }
    }
    None
}
fn handshake(sock:&mut UnixStream)->Option<()>{
    sock.set_write_timeout(Some(Duration::from_secs(2))).ok()?;
    sock.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    let mut hello=rpc::Packet::new();
    std::fmt::Write::write_str(&mut hello,rpc::HELLO).ok()?;
    sock.write_all(hello.data(0)).ok()?;
    receive(sock)?;
    Some(())
}
fn receive(s:&mut UnixStream)->Option<()>{
    let mut head=[0;8];s.read_exact(&mut head).ok()?;
    if head[..4]!=1u32.to_le_bytes(){return None}
    let len=u32::from_le_bytes(head[4..].try_into().ok()?) as usize;
    if len>65536{return None}
    s.read_exact(&mut vec![0;len]).ok()
}
static CHANNEL:OnceLock<Sender<String>>=OnceLock::new();
#[no_mangle]
unsafe extern "C" fn presence(value:*const c_char) {
    if value.is_null(){return}
    let text=CStr::from_ptr(value).to_string_lossy().into_owned();
    if text.is_empty() && CHANNEL.get().is_none(){return}
    let tx=CHANNEL.get_or_init(||{
        let (tx,rx)=mpsc::channel::<String>();
        std::thread::spawn(move||{
            let mut socket=None;
            let mut track=String::new();
            let mut count=0;
            loop {
                if track.is_empty(){match rx.recv(){Ok(t)=>track=t,Err(_)=>return}}
                else if let Ok(t)=rx.recv_timeout(Duration::from_secs(15)){track=t}
                else if let Some(ref mut s)=socket {
                    let s:&mut UnixStream=s;
                    let mut b=[0];
                    let _=s.set_nonblocking(true);
                    let alive=matches!(s.read(&mut b),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock);
                    let _=s.set_nonblocking(false);
                    if alive {continue}
                    socket=None;
                }
                while let Ok(t)=rx.try_recv(){track=t}
                if socket.is_none() && !track.is_empty(){socket=connect()}
                if let Some(s)=socket.as_mut(){
                    count+=1;
                    let mut p=rpc::Packet::new();
                    if p.activity(std::process::id(),count,&track).is_err() ||
                        s.write_all(p.data(1)).is_err() || receive(s).is_none() || track.is_empty(){socket=None}
                }
            }
        });
        tx
    });
    let _=tx.send(text);
}
fn main(){
    let js=CString::new(include_str!("player.js")).unwrap();
    let filters=CString::new(rules()).unwrap();
    std::process::exit(unsafe{app_run(js.as_ptr(),filters.as_ptr())});
}
#[test]
fn ipc_round_trip(){
    let (mut client,mut sock)=UnixStream::pair().unwrap();
    let worker=std::thread::spawn(move||{
        handshake(&mut sock).unwrap();
        for t in ["Track\nArtist",""] {
            let mut p=rpc::Packet::new();
            p.activity(42,1,t).unwrap();
            sock.write_all(p.data(1)).unwrap();
            receive(&mut sock).unwrap();
        }
    });
    client.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    for op in [0u32,1,1]{
        let mut h=[0;8];client.read_exact(&mut h).unwrap();
        assert_eq!(&h[..4],&op.to_le_bytes());
        let mut b=vec![0;u32::from_le_bytes(h[4..].try_into().unwrap()) as usize];
        client.read_exact(&mut b).unwrap();
        let data=String::from_utf8(b).unwrap();
        client.write_all(&[1,0,0,0,2,0,0,0,123,125]).unwrap();
        if op==0 {assert_eq!(data,rpc::HELLO)}
        else if data.contains("Track") {
            assert!(data.contains("Artist"));

        }else{assert!(data.ends_with("null}}"))}
    }
    worker.join().unwrap();
}

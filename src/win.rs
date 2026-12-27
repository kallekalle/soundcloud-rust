#![no_std]
#![no_main]
#![windows_subsystem="windows"]
#![allow(non_snake_case,static_mut_refs)]
// Windows x64 only. All UI state and COM callbacks belong to the main STA.
mod policy;
mod rpc;
use core::{mem::{size_of,zeroed},ptr::{null,null_mut},fmt::Write};
type H=usize;
type W=*const u16;
type P=*mut u16;
#[repr(C)]
#[derive(Copy,Clone)]
struct Rect(i32,i32,i32,i32);
#[repr(C)]
struct Class {style:u32,callback:unsafe extern "system" fn(H,u32,H,H)->H,extra:i32,window:i32,instance:H,icon:H,cursor:H,brush:H,menu:W,name:W}
#[repr(C)]
struct Tray{size:u32,hwnd:H,id:u32,flags:u32,message:u32,icon:H,tip:[u16;128],rest:[u8;680]}
#[link(name="user32",kind="raw-dylib")]
extern "system" {
    fn RegisterClassW(c:*const Class)->u16;
    fn LoadIconW(i:H,name:W)->H;
    fn LoadCursorW(i:H,name:W)->H;
    fn CreateWindowExW(e:u32,c:W,t:W,s:u32,x:i32,y:i32,w:i32,h:i32,parent:H,m:H,i:H,p:H)->H;
    fn ShowWindow(h:H,c:i32)->i32;
    fn GetMessageW(m:*mut H,h:H,a:u32,b:u32)->i32;
    fn DispatchMessageW(m:*const H)->H;
    fn TranslateMessage(m:*const H)->i32;
    fn DefWindowProcW(h:H,m:u32,w:H,l:H)->H;
    fn GetClientRect(h:H,r:*mut Rect)->i32;
    fn GetWindowRect(h:H,r:*mut Rect)->i32;
    fn SetWindowPos(h:H,after:H,x:i32,y:i32,w:i32,height:i32,flags:u32)->i32;
    fn SetForegroundWindow(h:H)->i32;
    fn CreatePopupMenu()->H;
    fn DestroyMenu(m:H)->i32;
    fn AppendMenuW(m:H,f:u32,id:H,t:W)->i32;
    fn GetCursorPos(xy:*mut i32)->i32;
    fn TrackPopupMenu(m:H,f:u32,x:i32,y:i32,r:i32,h:H,p:H)->i32;
    fn PostQuitMessage(n:i32);
    fn MessageBoxW(h:H,text:W,title:W,f:u32)->i32;
    fn SetProcessDPIAware()->i32;
    fn GetDpiForWindow(h:H)->u32;
    fn SetTimer(h:H,id:H,time:u32,callback:H)->H;
    fn KillTimer(h:H,id:H)->i32;
    fn IsWindowVisible(h:H)->i32;
    fn RegisterWindowMessageW(s:W)->u32;
}
#[link(name="kernel32",kind="raw-dylib")]
extern "system" {
    fn ExitProcess(n:u32)->!;
    fn GetModuleHandleW(s:W)->H;
    fn GetEnvironmentVariableW(name:W,out:P,n:u32)->u32;
    fn GetCurrentProcessId()->u32;
    fn GetTickCount64()->u64;
    fn CreateFileW(name:W,access:u32,share:u32,security:H,creation:u32,flags:u32,template:H)->H;
    fn WriteFile(h:H,b:*const u8,n:u32,count:*mut u32,o:H)->i32;
    fn ReadFile(h:H,b:*mut u8,n:u32,count:*mut u32,o:H)->i32;
    fn PeekNamedPipe(h:H,b:H,n:u32,c:H,available:*mut u32,left:H)->i32;
    fn CloseHandle(h:H)->i32;
    fn WideCharToMultiByte(cp:u32,flags:u32,s:W,n:i32,out:*mut u8,size:i32,d:H,u:H)->i32;
}
#[link(name="ole32",kind="raw-dylib")]
extern "system"{fn CoInitializeEx(p:H,f:u32)->i32;fn CoTaskMemFree(p:P);}
#[link(name="shell32",kind="raw-dylib")]
extern "system"{fn Shell_NotifyIconW(op:u32,p:*const Tray)->i32;fn ShellExecuteW(h:H,op:W,url:W,args:W,dir:W,show:i32)->H;}
#[link(name="WebView2Loader",kind="raw-dylib")]
extern "system"{fn CreateCoreWebView2EnvironmentWithOptions(folder:W,user:W,opt:H,handler:&Handler)->i32;}
#[panic_handler]
fn panic(_:&core::panic::PanicInfo)->!{unsafe{ExitProcess(2)}}
#[no_mangle]
unsafe extern "C" fn memcpy(dst:*mut u8,src:*const u8,len:H)->*mut u8 {
    for i in 0..len{dst.add(i).write_volatile(src.add(i).read())} dst
}
#[no_mangle]
unsafe extern "C" fn memset(dst:*mut u8,v:i32,len:H)->*mut u8 {
    for i in 0..len{dst.add(i).write_volatile(v as u8)} dst
}
#[no_mangle]
unsafe extern "C" fn memcmp(a:*const u8,b:*const u8,len:H)->i32 {
    for i in 0..len{let d=*a.add(i) as i32-*b.add(i) as i32;if d!=0{return d}} 0
}
static mut TASKBAR:u32=0;
static mut WIN:H=0;
static mut ENV:H=0;
static mut CONTROL:H=0;
static mut WEB:H=0;
static mut ICON:Tray=unsafe{zeroed()};
static mut MINI:bool=false;
static mut PREV:Rect=Rect(0,0,0,0);
static mut DISCORD:bool=false;
static mut TRACK:[u8;1024]=[0;1024];
static mut PIPE:H=0;
static mut BUFFER:[u16;16384]=[0;16384];
fn wide(s:&str,buf:&mut [u16])->W{
    let mut n=0;
    for c in s.encode_utf16().take(buf.len()-1){buf[n]=c;n+=1}
    buf[n]=0;buf.as_ptr()
}
unsafe fn text<'a>(s:W,b:&'a mut [u8])->&'a str{
    if s.is_null(){return ""}
    let n=WideCharToMultiByte(65001,0,s,-1,b.as_mut_ptr(),b.len() as i32,0,0);
    if n<=0{return ""}
    core::str::from_utf8_unchecked(&b[..n as usize-1])
}
unsafe fn fail()->!{
    MessageBoxW(WIN,wide("Cannot start SoundCloud. Check Microsoft Edge WebView2 Runtime and restart.",&mut [0;160]),wide("SoundCloud",&mut [0;20]),16);
    Shell_NotifyIconW(2,&ICON);ExitProcess(1)
}
// COM method offsets match the base interfaces of Microsoft.Web.WebView2 1.0.2903.40.
// Windows x64 uses one register slot for every pointer / integer argument.
macro_rules! call {
    ($obj:expr, $slot:expr $(,$arg:expr => $ty:ty)*)=>{{
        let obj=$obj;
        let method=*(*(obj as *const *const H)).add($slot);
        let f:unsafe extern "system" fn(H,$($ty),*)->i32=core::mem::transmute(method);
        f(obj,$($arg),*)
    }}
}
type Invoke=unsafe extern "system" fn(&Handler,H,H)->i32;
#[repr(C)]
struct Table{query:unsafe extern "system" fn(&Handler,*const [u8;16],*mut H)->i32,
    add:extern "system" fn(H)->u32,release:extern "system" fn(H)->u32,invoke:Invoke}
#[repr(C)]
struct Handler(&'static Table,u128);
extern "system" fn retain(_:H)->u32{2}
extern "system" fn release(_:H)->u32{1}
unsafe extern "system" fn query(this:&Handler,id:*const [u8;16],out:*mut H)->i32{
    let guid=u128::from_le_bytes(*id);
    if guid==this.1 || guid==0x46000000000000c00000000000000000{
        *out=this as *const _ as H;0
    }else{*out=0;0x80004002u32 as i32}
}
macro_rules! handler {
    ($name:ident,$f:ident,$id:expr)=>{
        static $name:Handler=Handler(&Table{query,add:retain,release,invoke:$f},$id);
    }
}
mod win_bar;
handler!(ENVIRONMENT,environment,0x4dc16cee4f12b5b64bd2c9d84e8a3389);
handler!(CONTROLLER,controller,0x8cf6e7bdf5c927814260c9b76c4819f3);
handler!(INSTALLED,installed,0x17eafc95788e6fbc47b59b11b99369f3);
handler!(RESOURCE,resource,0x715dd24163e7e880464615f1ab00b74c);
handler!(NAVIGATION,navigation,0xe376bd1f88f8dc9d432bf36d9adbe429);
handler!(POPUP,popup,0x5156aba73f2daf974989c81cd4c185fe);
handler!(MESSAGE,message,0xd2cb1ea08e89078e49fa00e657213f19);
unsafe extern "system" fn environment(_:&Handler,result:H,env:H)->i32{
    if (result as i32)<0||env==0{fail()}
    ENV=env;call!(env,1);
    if call!(ENV,3,WIN=>H,&CONTROLLER=>&Handler)<0{fail()} 0
}
unsafe fn resize(){
    win_bar::layout();
    if CONTROL==0{return}
    let mut r=Rect(0,0,0,0);
    GetClientRect(WIN,&mut r);
    r.1=win_bar::height(WIN).min(r.3);
    call!(CONTROL,6,r=>Rect);
}
unsafe extern "system" fn controller(_:&Handler,result:H,c:H)->i32{
    if (result as i32)<0||c==0{fail()}
    CONTROL=c;call!(c,1);
    if call!(c,25,&raw mut WEB=>*mut H)<0||WEB==0{fail()}
    let mut settings=0;
    if call!(WEB,3,&mut settings=>*mut H)>=0{
        for n in [10,16]{call!(settings,n,0=>i32);}
        call!(settings,2);
    }
    let mut token=0i64;
    for (slot,cb) in [(7,&NAVIGATION),(44,&POPUP),(34,&MESSAGE),(55,&RESOURCE)]{
        if call!(WEB,slot,cb=>&Handler,&mut token=>*mut i64)<0{fail()}
    }
    // Register only matching URL families. The callback validates the parsed host again.
    for d in policy::HOSTS.iter().copied().chain(policy::PATHS.iter().map(|(h,_)|*h)){
        let mut b=[0u16;128];
        let mut n=0;
        for v in "*://*".encode_utf16().chain(d.encode_utf16()).chain("/*".encode_utf16()){
            b[n]=v;n+=1;
        }
        if call!(WEB,57,b.as_ptr()=>W,0=>i32)<0{fail()}
    }
    resize();call!(c,4,1=>i32);
    let script=wide(include_str!("player.js"),&mut BUFFER);
    if call!(WEB,27,script=>W,&INSTALLED=>&Handler)<0{fail()} 0
}
unsafe extern "system" fn installed(_:&Handler,result:H,_:H)->i32{
    if (result as i32)<0{fail()}
    call!(WEB,5,wide("https://soundcloud.com/",&mut [0;40])=>W)
}
fn parse(s:&str)->(&str,&str){
    let u=s.strip_prefix("https://").or_else(||s.strip_prefix("http://")).unwrap_or("");
    let n=u.find('/').unwrap_or(u.len());
    (&u[..n],&u[n..])
}
unsafe extern "system" fn resource(_:&Handler,_:H,a:H)->i32{
    let mut req=0;
    if call!(a,3,&mut req=>*mut H)<0 || req==0{return 0}
    let mut url=null_mut();
    call!(req,3,&mut url=>*mut P);call!(req,2);
    let mut b=[0;2048];
    let (host,path)=parse(text(url,&mut b));CoTaskMemFree(url);
    if policy::blocked(host,path){
        let mut response=0;
        if call!(ENV,4,0=>H,204=>i32,wide("No Content",&mut [0;20])=>W,wide("Cache-Control: no-store",&mut [0;32])=>W,&mut response=>*mut H)>=0 && response!=0 {
            call!(a,5,response=>H);call!(response,2);
        }
    }
    0
}
unsafe extern "system" fn navigation(_:&Handler,_:H,a:H)->i32{
    let mut url=null_mut();call!(a,3,&mut url=>*mut P);
    let mut b=[0;2048];
    let s=text(url,&mut b);
    if !s.starts_with("https://") || !policy::trusted(parse(s).0){
        call!(a,8,1=>i32);
        let mut user=0;
        call!(a,4,&mut user=>*mut i32);
        if user!=0 && s.starts_with("https://"){ShellExecuteW(WIN,null(),url,null(),null(),1);}
    }
    CoTaskMemFree(url);0
}
unsafe extern "system" fn popup(_:&Handler,_:H,a:H)->i32{
    let mut url=null_mut();call!(a,3,&mut url=>*mut P);
    let mut b=[0;2048];let s=text(url,&mut b);
    if s!="about:blank" && !(s.starts_with("https://")&&policy::trusted(parse(s).0)){
        call!(a,6,1=>i32);
        let mut user=0;call!(a,8,&mut user=>*mut i32);
        if s.starts_with("https://")&&(user!=0||parse(s).0=="genius.com"){
            ShellExecuteW(WIN,null(),url,null(),null(),1);
        }
    }
    CoTaskMemFree(url);0
}
unsafe extern "system" fn message(_:&Handler,_:H,a:H)->i32{
    let mut url=null_mut();call!(a,3,&mut url=>*mut P);
    let mut b=[0;2048];let s=text(url,&mut b);CoTaskMemFree(url);
    if s.starts_with("https://soundcloud.com/")||s.starts_with("https://www.soundcloud.com/"){
        let mut body=null_mut();
        if call!(a,5,&mut body=>*mut P)>=0{
            TRACK.fill(0);
            let len=text(body,&mut TRACK).len();CoTaskMemFree(body);
            if len==0 || len>900 {TRACK.fill(0);}
            if DISCORD {update(true)}
        }
    }
    0
}
unsafe fn write_packet(bytes:&[u8])->bool{
    let mut n=0;
    WriteFile(PIPE,bytes.as_ptr(),bytes.len() as u32,&mut n,0)!=0&&n==bytes.len() as u32
}
unsafe fn disconnect(){
    if PIPE!=0 {CloseHandle(PIPE);PIPE=0;}
}
unsafe fn update(mut changed:bool){
    if !DISCORD || TRACK[0]==0{KillTimer(WIN,1);disconnect();return}
    if changed {SetTimer(WIN,1,15000,0);}
    if PIPE!=0{
        let mut available=0;
        if PeekNamedPipe(PIPE,0,0,0,&mut available,0)==0 {disconnect()}
        else if available>0 {
            let mut input=[0u8;1024];let mut got=0;
            ReadFile(PIPE,input.as_mut_ptr(),available.min(1024),&mut got,0);
        }
    }
    let mut packet=rpc::Packet::new();
    if PIPE==0{
        for i in 0..10{
            let mut name=[0u16;40];
            let base=r"\\.\pipe\discord-ipc-";
            wide(base,&mut name);name[base.len()]=48+i;
            let file=CreateFileW(name.as_ptr(),0xc0000000,0,0,3,0x00100000,0);
            if file!=H::MAX{PIPE=file;break}
        }
        if PIPE==0{return}
        let _=packet.write_str(rpc::HELLO);
        if !write_packet(packet.data(0)){disconnect();return}
        changed=true;
    }
    if changed{
        let end=TRACK.iter().position(|v|*v==0).unwrap_or(0);
        if let Ok(t)=core::str::from_utf8(&TRACK[..end]){
            if packet.activity(GetCurrentProcessId(),GetTickCount64(),t).is_ok()&&!write_packet(packet.data(1)){disconnect()}
        }
    }
}
unsafe fn execute(js:&str){
    if WEB!=0 {call!(WEB,29,wide(js,&mut [0;128])=>W,0=>H);}
}
unsafe fn show(){
    ShowWindow(WIN,9);SetForegroundWindow(WIN);
}
unsafe fn menu(){
    let m=CreatePopupMenu();
    for (i,s) in ["Show SoundCloud","Back","Forward","Reload","Previous track","Play / Pause",
                   "Next track","Search Genius","Mini player","Discord Rich Presence","Volume boost","Quit"].iter().enumerate(){
        if matches!(i,1|4|7|11){AppendMenuW(m,0x800,0,null());}
        if i==10{
            let v=CreatePopupMenu();
            for (j,pct) in ["100%","125%","150%","175%","200%","225%","250%","275%","300%"].iter().enumerate(){
                AppendMenuW(v,0,100+j,wide(pct,&mut [0;10]));
            }
            AppendMenuW(m,16,v,wide(s,&mut [0;30]));
        }else{
            let checked=(i==8&&MINI)||(i==9&&DISCORD);
            AppendMenuW(m,if checked{8}else{0},i+1,wide(s,&mut [0;40]));
        }
    }
    let mut pt=[0;2];GetCursorPos(pt.as_mut_ptr());SetForegroundWindow(WIN);
    let cmd=TrackPopupMenu(m,0x102,pt[0],pt[1],0,WIN,0);
    DestroyMenu(m);
    match cmd {
        1=>show(),
        2|3|4 if WEB!=0=>{call!(WEB,[40,41,31][cmd as usize-2]);}
        5=>execute("window.scLite?.prev()"),6=>execute("window.scLite?.play()"),
        7=>execute("window.scLite?.next()"),8=>execute("window.scLite?.genius()"),
        9=>{
            show(); MINI=!MINI;
            if MINI{
                GetWindowRect(WIN,&raw mut PREV);
                let d=GetDpiForWindow(WIN) as i32;
                SetWindowPos(WIN,H::MAX,0,0,460*d/96,140*d/96,2);
            }else{
                let Rect(x,y,r,b)=PREV;
                SetWindowPos(WIN,H::MAX-1,x,y,r-x,b-y,0);
            }
        }
        10=>{DISCORD=!DISCORD;update(true)}
        12=>PostQuitMessage(0),
        100..=108=>execute(["window.scLite?.volume(1)","window.scLite?.volume(1.25)","window.scLite?.volume(1.5)",
            "window.scLite?.volume(1.75)","window.scLite?.volume(2)","window.scLite?.volume(2.25)",
            "window.scLite?.volume(2.5)","window.scLite?.volume(2.75)","window.scLite?.volume(3)"][cmd as usize-100]),
        _=>{}
    }
}
unsafe extern "system" fn proc(h:H,m:u32,w:H,l:H)->H{
    match m{
        id if id==TASKBAR && id!=0=>{Shell_NotifyIconW(0,&ICON);}
        // The native frame painter can overwrite the top six client rows
        // after a frame change. Let Windows update activation without painting.
        0x85=>return 0, // WM_NCPAINT
        0x86=>return DefWindowProcW(h,m,w,H::MAX), // WM_NCACTIVATE
        0x83 if l!=0=>{ // WM_NCCALCSIZE
            // Both forms start with a RECT. Keep native resize borders on the
            // sides and bottom, and the work-area inset when maximized.
            let rect=l as *mut Rect;
            let top=(*rect).1;
            DefWindowProcW(h,m,w,l);
            if win_bar::restored(h) {(*rect).1=top;}
            return 0
        }
        0x84=>return win_bar::hit(h,l), // WM_NCHITTEST
        0x2b=>return win_bar::draw(w,l), // WM_DRAWITEM
        0x111 if win_bar::command(w,l)=>{}
        0x24 if l!=0=>{
            DefWindowProcW(h,m,w,l);
            let min=(l as *mut i32).add(6); // MINMAXINFO.ptMinTrackSize
            let dpi=GetDpiForWindow(h) as i32;
            *min=(if MINI{440}else{800})*dpi/96;
            *min.add(1)=(if MINI{136}else{500})*dpi/96;
        }
        5=>{resize();if CONTROL!=0{call!(CONTROL,4,(w!=1) as i32=>i32);}}
        7 if CONTROL!=0=>{call!(CONTROL,12,0=>i32);}
        16=>{ShowWindow(h,0);if CONTROL!=0{call!(CONTROL,4,0=>i32);}}
        24 if CONTROL!=0=>{call!(CONTROL,4,w as i32=>i32);}
        0x113 if w==1=>update(false),
        0x8001 if l==0x205=>menu(),
        0x8001 if l==0x203=>{if IsWindowVisible(h)!=0{ShowWindow(h,0);}else{show()}}
        _=>return DefWindowProcW(h,m,w,l),
    }
    0
}
#[no_mangle]
pub unsafe extern "system" fn entry()->!{
    SetProcessDPIAware();
    if CoInitializeEx(0,2)<0{fail()}
    let instance=GetModuleHandleW(null());
    let mut name=[0;40];let class=wide("SoundCloudRust",&mut name);
    let mut icon=LoadIconW(instance,1 as W);
    if icon==0 {icon=LoadIconW(0,32512 as W);}
    let c=Class{style:3,callback:proc,extra:0,window:0,instance,icon,cursor:LoadCursorW(0,32512 as W),brush:win_bar::brush(),menu:null(),name:class};
    if RegisterClassW(&c)==0{fail()}
    WIN=CreateWindowExW(0,class,wide("SoundCloud",&mut [0;20]),0x820f0000,i32::MIN,0,1200,820,0,0,instance,0);
    if WIN==0{fail()}
    win_bar::setup(instance);
    ICON.size=size_of::<Tray>() as u32;ICON.hwnd=WIN;ICON.id=1;ICON.flags=7;
    ICON.message=0x8001;ICON.icon=icon;wide("SoundCloud",&mut ICON.tip);
    if Shell_NotifyIconW(0,&ICON)==0{fail()}
    TASKBAR=RegisterWindowMessageW(wide("TaskbarCreated",&mut [0;32]));
    ShowWindow(WIN,1);
    let mut path=[0u16;512];
    let n=GetEnvironmentVariableW(wide("LOCALAPPDATA",&mut [0;30]),path.as_mut_ptr(),512) as usize;
    if n==0||n>470{fail()}
    wide(r"\KalleSoundCloudRust",&mut path[n..]);
    if CreateCoreWebView2EnvironmentWithOptions(null(),path.as_ptr(),0,&ENVIRONMENT)<0{fail()}
    let mut msg=[0usize;8];
    while GetMessageW(msg.as_mut_ptr(),0,0,0)>0{TranslateMessage(msg.as_ptr());DispatchMessageW(msg.as_ptr());}
    disconnect();Shell_NotifyIconW(2,&ICON);
    if CONTROL!=0{call!(CONTROL,24);}
    win_bar::dispose();
    ExitProcess(0)
}

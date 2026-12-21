// Discord local IPC. No tokens or HTTP calls. One outstanding activity at a time.
use core::fmt::{self,Write};
pub const HELLO:&str = r#"{"v":1,"client_id":"1584207768171061252"}"#;
pub struct Packet { bytes:[u8;1536], len:usize }
impl Write for Packet {
    fn write_str(&mut self,s:&str)->fmt::Result{
        let end=self.len+s.len();
        if end>self.bytes.len(){return Err(fmt::Error)}
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len=end;
        Ok(())
    }
}
impl Packet {
    pub const fn new()->Self{Self{bytes:[0;1536],len:8}}
    pub fn data(&mut self,opcode:u32)->&[u8]{
        self.bytes[..4].copy_from_slice(&opcode.to_le_bytes());
        self.bytes[4..8].copy_from_slice(&((self.len-8) as u32).to_le_bytes());
        &self.bytes[..self.len]
    }
    fn quoted(&mut self,text:&str)->fmt::Result{
        self.write_char('"')?;
        for c in text.chars().filter(|c|!c.is_control()).take(100){
            if c=='"' || c=='\\'{self.write_char('\\')?}
            self.write_char(c)?;
        }
        self.write_char('"')
    }
    pub fn activity(&mut self,pid:u32,nonce:u64,track:&str)->fmt::Result{
        self.len=8;
        write!(self,r#"{{"cmd":"SET_ACTIVITY","nonce":"{}","args":{{"pid":{},"activity":"#,nonce,pid)?;
        if track.is_empty(){self.write_str("null")?}
        else {
            let (title,artist)=track.split_once('\n').unwrap_or((track,""));
            self.write_str(r#"{"type":2,"details":"#)?;
            self.quoted(title)?;
            if !artist.is_empty(){self.write_str(r#","state":"#)?;self.quoted(artist)?}
            self.write_char('}')?;
        }
        self.write_str("}}")
    }
}
#[test]
fn envelope(){
    let mut p=Packet::new();
    p.activity(3,10,"A\"B\nArtist").unwrap();
    let data=p.data(1);
    assert_eq!(&data[4..8],&((data.len()-8) as u32).to_le_bytes());
    assert!(core::str::from_utf8(&data[8..]).unwrap().contains(r#""details":"A\"B""#));
    p.activity(3,11,"").unwrap();
    assert!(p.data(1).ends_with(b"null}}"));
}

// The WebView starts below this native strip. Windows still handles edge resizing,
// dragging, double-click zoom, and the system menu through hit testing.
use super::*;

const FIRST: usize = 201;
const BUTTONS: [&str; 7] = [
    "Close", "Maximize or restore", "Minimize", "Reload", "Forward", "Back", "Search Genius"
];
const PNG: [&[u8]; 4] = [
    include_bytes!("../assets/refreshbutton.png"),
    include_bytes!("../assets/forwardbutton.png"),
    include_bytes!("../assets/backbutton.png"),
    include_bytes!("../assets/genius2.png"),
];
static mut HANDLES: [H; 7] = [0; 7];
static mut IMAGES: [H; 4] = [0; 4];
static mut STREAMS: [H; 4] = [0; 4];
static mut TOKEN: H = 0;
static mut BACKGROUND: H = 0;

#[repr(C)]
struct Startup { version: u32, callback: H, no_thread: i32, no_external: i32 }
#[repr(C)]
struct DrawItem {
    kind: u32, id: u32, item: u32, action: u32, state: u32,
    hwnd: H, dc: H, area: Rect, data: H,
}

#[link(name="gdiplus",kind="raw-dylib")]
extern "system" {
    fn GdiplusStartup(token:*mut H, input:&Startup, output:H)->i32;
    fn GdiplusShutdown(token:H);
    fn GdipLoadImageFromStream(stream:H, image:*mut H)->i32;
    fn GdipDisposeImage(image:H)->i32;
    fn GdipCreateFromHDC(dc:H, graphics:*mut H)->i32;
    fn GdipDrawImageRectI(g:H, img:H, x:i32,y:i32,w:i32,h:i32)->i32;
    fn GdipDeleteGraphics(g:H)->i32;
}
#[link(name="shlwapi",kind="raw-dylib")]
extern "system" { fn SHCreateMemStream(data:*const u8, size:u32)->H; }
#[link(name="gdi32",kind="raw-dylib")]
extern "system" {
    fn CreateSolidBrush(rgb:u32)->H;
    fn DeleteObject(obj:H)->i32;
    fn CreatePen(style:i32,width:i32,rgb:u32)->H;
    fn SelectObject(dc:H,obj:H)->H;
    fn MoveToEx(dc:H,x:i32,y:i32,old:H)->i32;
    fn LineTo(dc:H,x:i32,y:i32)->i32;
}
#[link(name="user32",kind="raw-dylib")]
extern "system" {
    fn FillRect(dc:H,r:&Rect,brush:H)->i32;
    fn IsZoomed(h:H)->i32;
    fn ScreenToClient(h:H,pt:*mut i32)->i32;
    fn SetFocus(h:H)->H;
}
#[link(name="dwmapi",kind="raw-dylib")]
extern "system" { fn DwmSetWindowAttribute(h:H,key:u32,p:&u32,len:u32)->i32; }

unsafe fn px(h:H,unit:i32)->i32 {
    (GetDpiForWindow(h) as i32 * unit + 48) / 96
}
pub unsafe fn height(h:H)->i32 { px(h,40) }
pub unsafe fn brush()->H {
    BACKGROUND=CreateSolidBrush(0x121212);
    BACKGROUND
}
pub unsafe fn setup(instance:H) {
    // Opt into dark edges where supported. The caption background is drawn by the app.
    DwmSetWindowAttribute(WIN,20,&1,4);
    DwmSetWindowAttribute(WIN,34,&0x121212,4);
    let config=Startup{version:1,callback:0,no_thread:0,no_external:1};
    if GdiplusStartup(&raw mut TOKEN,&config,0)!=0 { fail() }
    for (i,png) in PNG.iter().enumerate(){
        STREAMS[i]=SHCreateMemStream(png.as_ptr(),png.len() as u32);
        if STREAMS[i]==0 || GdipLoadImageFromStream(STREAMS[i],&mut IMAGES[i])!=0 { fail() }
    }
    for (i,label) in BUTTONS.iter().enumerate(){
        // BS_OWNERDRAW | WS_CHILD | WS_VISIBLE. Button labels remain accessible.
        HANDLES[i]=CreateWindowExW(0,wide("BUTTON",&mut [0;10]),wide(label,&mut [0;32]),
            0x5000000b,0,0,1,1,WIN,FIRST+i,instance,0);
        if HANDLES[i]==0 { fail() }
    }
    layout();
}
pub unsafe fn dispose(){
    for i in 0..4 {
        GdipDisposeImage(IMAGES[i]);
        call!(STREAMS[i],2);
    }
    GdiplusShutdown(TOKEN);
}
pub unsafe fn layout(){
    if WIN==0 || HANDLES[6]==0 {return}
    let mut r=Rect(0,0,0,0);
    GetClientRect(WIN,&mut r);
    let compact=r.2<px(WIN,540);
    let mut right=r.2;
    for i in 0..7 {
        let w=px(WIN,match i {
            0..=2=>46, 6=>if compact{98}else{124}, _=>if compact{38}else{58},
        });
        if i==3 {right-=px(WIN,9)}
        right-=w;
        SetWindowPos(HANDLES[i],0,right,0,w,height(WIN),0x14);
    }
}
pub unsafe fn restored(h:H)->bool { IsZoomed(h)==0 }
pub unsafe fn hit(h:H,l:H)->H {
    let hit=DefWindowProcW(h,0x84,0,l);
    if hit!=1 {return hit}
    let mut p=[l as i16 as i32,(l>>16) as i16 as i32];
    ScreenToClient(h,p.as_mut_ptr());
    // The top resize strip now lies inside the client area.
    if restored(h) && p[1]>=0 && p[1]<px(h,6) {return 12} // HTTOP
    if p[1]<0 || p[1]>=height(h) {return 1}
    // Keep the child buttons in the client area instead of dragging over them.
    let mut bounds=Rect(0,0,0,0);
    if HANDLES[6]!=0 && GetWindowRect(HANDLES[6],&mut bounds)!=0 &&
       (l as i16 as i32)>=bounds.0 {return 1}
    2 // HTCAPTION
}
pub unsafe fn command(w:H,l:H)->bool{
    if !(FIRST..FIRST+7).contains(&w) || l!=HANDLES[w-FIRST] {return false}
    match w-FIRST {
        0=>{ ShowWindow(WIN,0); }
        1=>{ ShowWindow(WIN,if IsZoomed(WIN)!=0 {9} else {3}); }
        2=>{ ShowWindow(WIN,6); }
        3..=5 if WEB!=0=>{
            call!(WEB,[31,41,40][w-FIRST-3]);
            SetFocus(WIN);
        }
        6=>execute("window.scLite?.genius()"),
        _=>{}
    }
    true
}
pub unsafe fn draw(w:H,l:H)->H {
    if !(FIRST..FIRST+7).contains(&w) || l==0 {return 0}
    let d=&*(l as *const DrawItem);
    let i=w-FIRST;
    let dc=d.dc;
    let down=d.state&1!=0;
    if down || d.state&0x40!=0 {
        let brush=CreateSolidBrush(if i==0 {0x3020c8} else if down {0x414141} else {0x292929});
        FillRect(dc,&d.area,brush);
        DeleteObject(brush);
    }else{ FillRect(dc,&d.area,BACKGROUND); }
    let (x,y)=(d.area.2/2,d.area.3/2+down as i32);
    if i>=3 {
        let mut g=0;
        if GdipCreateFromHDC(dc,&mut g)==0 {
            let width=px(WIN,if i==6{89}else{21});
            let height=px(WIN,if i==6{20}else{21});
            GdipDrawImageRectI(g,IMAGES[i-3],x-width/2,y-height/2,width,height);
            GdipDeleteGraphics(g);
        }
    }else{
        let pen=CreatePen(0,px(WIN,1),0xdcdcdc);
        let old=SelectObject(dc,pen);
        let a=px(WIN,5);
        let line=|x1,y1,x2,y2|{MoveToEx(dc,x1,y1,0);LineTo(dc,x2,y2);};
        match i {
            0=>{line(x-a,y-a,x+a+1,y+a+1);line(x+a,y-a,x-a-1,y+a+1);}
            1=>{
                let shift=if IsZoomed(WIN)!=0{px(WIN,2)}else{0};
                let (r,t)=(x+a-shift,y-a+shift);
                line(x-a,t,r,t);line(r,t,r,y+a);line(r,y+a,x-a,y+a);line(x-a,y+a,x-a,t);
                if shift>0 {
                    line(x-a+shift,t,x-a+shift,y-a);
                    line(x-a+shift,y-a,x+a,y-a); line(x+a,y-a,x+a,y+a-shift+1);
                    line(x+a,y+a-shift,r,y+a-shift);
                }
            }
            _=>line(x-a,y,x+a+1,y),
        }
        SelectObject(dc,old);DeleteObject(pen);
    }
    1
}

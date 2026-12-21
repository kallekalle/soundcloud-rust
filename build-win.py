"""Build on Windows or cross-link with rust-lld. Pass an extracted WebView2 NuGet directory."""
from pathlib import Path
import struct, subprocess, shutil, sys, os
os.chdir(Path(__file__).parent)
sdk=Path(sys.argv[1]).resolve()
out=Path('dist/windows-x64')
out.mkdir(exist_ok=True,parents=True)
Path('build').mkdir(exist_ok=True)
def resource(t,i,b):
    return struct.pack('<IIHHHHIHHII',len(b),32,65535,t,65535,i,0,0x1030 if t else 0,0,0,0)+b+b'\0'*(-len(b)%4)
ico=Path('assets/icon.ico').read_bytes()
count=int.from_bytes(ico[4:6],'little')
res=resource(0,0,b'')
group=ico[:4]+struct.pack('<H',0)
n=0
for j in range(count):
    entry=ico[6+j*16:22+j*16]
    if entry[0] not in (16,32,48,64,0): continue
    size,off=struct.unpack('<II',entry[8:])
    n+=1
    group+=entry[:12]+struct.pack('<H',n)
    res+=resource(3,n,ico[off:off+size])
assert n
res+=resource(14,1,group[:4]+struct.pack('<H',n)+group[6:])
Path('build/icon.res').write_bytes(res)
subprocess.run(['rustc','--edition=2021','src/win.rs','--target=x86_64-pc-windows-msvc',
    '-Cpanic=abort','-Copt-level=z','-Clto=fat','-Ccodegen-units=1','-Clinker=rust-lld',
    '-Clink-arg=/entry:entry','-Clink-arg=/nodefaultlib','-Clink-arg=build/icon.res',
    '-Clink-arg=/brepro','-o',str(out/'SoundCloud.exe')],check=True)
shutil.copyfile(sdk/'build/native/x64/WebView2Loader.dll',out/'WebView2Loader.dll')
shutil.copyfile(sdk/'LICENSE.txt',out/'WebView2-LICENSE.txt')

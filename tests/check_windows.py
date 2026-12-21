"""Small PE32+ smoke check for the packaged x64 app."""
from pathlib import Path
from struct import unpack_from
root=Path(__file__).resolve().parents[1]/'dist/windows-x64'
def image(name):
    data=(root/name).read_bytes()
    pe=unpack_from('<I',data,60)[0]
    assert data[:2]==b'MZ' and data[pe:pe+4]==b'PE\0\0'
    assert unpack_from('<H',data,pe+4)[0]==0x8664
    opt=pe+24
    assert unpack_from('<H',data,opt)[0]==0x20b
    return data,opt
exe,header=image('SoundCloud.exe')
dll,_=image('WebView2Loader.dll')
assert unpack_from('<H',exe,header+68)[0]==2
assert unpack_from('<I',exe,header+16)[0]!=0
assert unpack_from('<I',exe,header+128)[0]!=0
symbol=b'CreateCoreWebView2EnvironmentWithOptions\0'
assert symbol in exe and symbol in dll
assert b'WebView2Loader.dll\0' in exe
assert (root/'WebView2-LICENSE.txt').is_file()
print('Windows GUI x64, resources, loader entry point and license OK')
for name in ['genius2','backbutton','forwardbutton','refreshbutton']:
    png=(root.parents[1]/'assets'/(name+'.png')).read_bytes()
    assert png in exe, name
assert b'creatorSubscriptionsButton.profileMenu__premium' in exe
print('Toolbar PNGs and profile upsell filter OK')

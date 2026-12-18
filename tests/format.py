"""Check emitted blocks and cross-decode fixtures with FFmpeg and gifsicle."""
import random
import struct
import subprocess as sp
import tempfile
from pathlib import Path

ENC='target/release/supergif'


def inspect(gif, w, h, frames, delay):
    buf = gif.read_bytes()
    assert buf[:6] == b'GIF89a' and buf[-1:] == b';'
    screen = buf[10]
    global_bits = (screen & 7) + 1
    assert 2 <= global_bits <= 8 and screen & 248 == 240
    assert struct.unpack_from('<HHBBB',buf,6) == (w,h,screen,0,0)
    loop = b'\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0'
    pos=13+(3<<global_bits)
    assert buf[pos:pos+len(loop)]==loop
    pos+=len(loop)
    locals_used=0
    for i in range(frames):
        assert buf[pos:pos+4] == b'\x21\xf9\x04\x05'
        gce=struct.unpack_from('<HBBB',buf,pos+4)
        x,y,r,b,flags=struct.unpack_from('<HHHHB',buf,pos+9)
        assert r>0 and b>0 and x+r<=w and y+b<=h
        if i==0:
            assert (x,y,r,b)==(0,0,w,h)
        assert flags==0 or 129<=flags<=135
        bits=(flags & 7)+1 if flags else global_bits
        assert gce==(delay,(1<<bits)-1,0,44)
        pos+=18
        if flags:
            locals_used+=1
            pos+=3<<bits
        assert buf[pos]==bits and buf[pos+1]>0
        pos+=1
        while buf[pos]:
            pos+=1+buf[pos]
        pos+=1
    assert pos==len(buf)-1
    return locals_used


def run():
    with tempfile.TemporaryDirectory() as root:
        raw = Path(root)/'frame.rgb'
        gif = Path(root)/'test.gif'
        unpacked = Path(root)/'flat.gif'
        def decode(path):
            return sp.check_output(['ffmpeg','-v','error','-xerror','-i',path,
                                    '-fps_mode','passthrough','-pix_fmt','rgb24','-f','rawvideo','-'])
        def case(w,h,fps,data,exact=True,rate=1):
            raw.write_bytes(data)
            sp.run([ENC,str(w),str(h),str(fps),raw,"--rate",str(rate),gif],check=True)
            inspect(gif,w,h,len(data)//(w*h*3),100//fps)
            sp.run(['gifsicle','--unoptimize',gif,'-o',unpacked],check=True)
            actual=decode(gif)
            assert len(actual)==len(data) and actual==decode(unpacked)
            if exact:
                assert actual==data
        red,blue=b'\xff\0\0',b'\0\0\xff'
        for fps in [1,2,4,5,10,20,25,50]:
            case(1,1,fps,red+red+blue)
        # Even a color seen once outside the training sample must survive.
        ramp = b''.join(bytes([v, v//3, 254-v]) for v in range(255))
        case(255,1,20,ramp + ramp[3:] + ramp[:3])
        case(512,512,20,red*262143+blue)
        case(13,17,20,red*221+blue+red*220+red*220+blue)
        case(1,80,25,red*80+blue*80+red*80)
        case(180,1,20,blue*360)
        rng=random.Random(777)
        for colors in [3,4,7,15,31,63,127,128]:
            palette=[bytes([v,200-v,2*v]) for v in range(colors)]
            case(160,120,20,b''.join(rng.choices(palette,k=160*120)))
        # Exact palettes bypass the lossy pass even with a high bit price.
        case(255,1,20,ramp + ramp[6:] + ramp[:6],rate=12)
        case(173,121,20,random.Random(7).randbytes(3*173*121*4),False,rate=0)
        case(173,121,20,random.Random(6).randbytes(3*173*121*4),False)
        for w,h,fps in [(0,1,20),(1,1,30),(1,1,100),(65536,1,25),(1,1,0),(140,28,25)]:
            result=sp.run([ENC,str(w),str(h),str(fps),raw,gif],stderr=sp.PIPE)
            assert result.returncode!=0
    print('Passed GIF89a layout, timing, invalid input, crop and cross-decoder fixtures.')


if __name__=='__main__':
    run()

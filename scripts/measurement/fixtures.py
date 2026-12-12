"""Independent literal wire/original-text recipe, never a packet reader or parser.
RCC106-24R1 Ch11 11.2.1.1 pp11-5..10, 11.2.1.4 pp11-11..12,
11.2.7.2 pp11-50..51; time 11.2.3.2 pp11-23..25.
"""
import hashlib
import struct

def frame(ch,seq,kind,srcc,body):
    data=4+len(body);length=(24+data+3)&~3
    b=bytearray(length)
    struct.pack_into('<HHIIBBBB',b,0,0xeb25,ch,length,data,6 if kind==17 else 9,seq%256,0,kind)
    b[24:28]=bytes([14,int(srcc),0,0]);b[28:28+len(body)]=body
    if kind==17:
        b[24:28]=bytes([17,0,0,0]);b[32:34]=bytes([1,0])
    struct.pack_into('<H',b,22,sum(struct.unpack('<11H',b[:22]))%65536)
    return b

def literal(kind,n):
    wire=bytearray();owners=[];receipts=[];channels=[];packets=0
    def packet(ch,seq,k,srcc,body):
        nonlocal packets
        wire.extend(frame(ch,seq,k,srcc,body));packets+=1
    def setup(id,ch,seq,srcc,body,new):
        if new:owners.append(bytearray());receipts.append(0);channels.append(ch)
        owners[id].extend(body);receipts[id]+=1;packet(ch,seq,1,srcc,body)
    def mark():packet(65533,0,17,False,bytes(6))
    def ordinary(ch):packet(ch,1,2,False,b'')
    if kind=='single':
        for i in range(n):
            body=b'A:b;'*((524288-88)//4) if i==0 else b'A:b;A:b;' if i==1 else b'' if i%31==0 else b'A:b;'
            setup(0,7,i,False,body,i==0)
            if i%64==0:ordinary(65534)
    elif kind=='interleaved':
        mark()
        for i in range({2:2,64:128,4096:2048}[n]):
            for id in range(2):setup(id,7+id,i,True,b'A:b;',i==0)
        mark();ordinary(65534)
        for id in range(2,n):setup(id,7+id,0,True,b'A:b;',True);mark();ordinary(65534)
    elif kind=='q':
        for id in range(n-1):setup(id,id,0,True,b'A:b;',True);mark()
        for _ in range(65536 if n==4097 else 64):ordinary(65534)
        setup(n-1,65532,0,True,b'C:d;',True);mark();ordinary(65534);ordinary(7);ordinary(7)
    else:raise ValueError(kind)
    return bytes(wire),b''.join(owners),dict(packets=packets,wire_bytes=len(wire),text_bytes=sum(map(len,owners)),owners=len(owners),receipts=receipts,channels=channels,owner_sha256=[hashlib.sha256(t).hexdigest() for t in owners])

def manifest(names):
    result={}
    for name in names:
        p=name.split(':');offset=int(p[0]=='view');route,kind,n=p[offset:];n=int(n)
        if route=='document':
            wire=text=b'A:b;'*(n//4);info=dict(wire_bytes=n,text_bytes=n,regions=n//4,owners=1)
        else:wire,text,info=literal(kind,n)
        # Per-owner receipt/channel schedule remains explicitly in the fixture program;
        # bind its full independent list as well as extent, text and wire hashes.
        import json
        info['schedule_sha256']=hashlib.sha256(json.dumps(info,sort_keys=True).encode()).hexdigest()
        info.pop('receipts',None);info.pop('channels',None);info.pop('owner_sha256',None)
        result[name]=dict(**info,wire_sha256=hashlib.sha256(wire).hexdigest(),text_sha256=hashlib.sha256(text).hexdigest())
    return result

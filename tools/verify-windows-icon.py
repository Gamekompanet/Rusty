"""Verify actual native PE icon-group resources and the version-info resource."""
import struct,sys
from pathlib import Path
b=Path(sys.argv[1]).read_bytes()
u16=lambda p: struct.unpack_from('<H',b,p)[0]
u32=lambda p: struct.unpack_from('<I',b,p)[0]
assert b[:2]==b'MZ'
pe=u32(0x3c);assert b[pe:pe+4]==b'PE\0\0'
n=u16(pe+6);osz=u16(pe+20);opt=pe+24
magic=u16(opt);assert magic in (0x10b,0x20b)
dirs=opt+(112 if magic==0x20b else 96)
resources_rva=u32(dirs+16)
sections=opt+osz
def off(rva):
    for i in range(n):
        pos=sections+i*40
        virtual_size,va,raw_size,raw=struct.unpack_from('<IIII',b,pos+8)
        if va<=rva<va+max(virtual_size,raw_size):
            return raw+rva-va
    raise AssertionError(f'Unmapped RVA {rva}')
root=off(resources_rva)
def listdir(rel):
    p=root+rel
    count=u16(p+12)+u16(p+14)
    return [struct.unpack_from('<II',b,p+16+i*8) for i in range(count)]
types=dict(listdir(0))
assert {3,14,16}.issubset(types), f'Missing RT_ICON/RT_GROUP_ICON/RT_VERSION: {types}'
group=types[14];assert group&0x80000000
entries=listdir(group&0x7fffffff)
name,lang=entries[0];assert lang&0x80000000
_,leaf=listdir(lang&0x7fffffff)[0];assert not leaf&0x80000000
p=root+leaf
rva,size=struct.unpack_from('<II',b,p)
g=b[off(rva):off(rva)+size]
reserved,kind,count=struct.unpack_from('<HHH',g,0)
assert kind==1 and count>=4
sizes={(g[6+i*14] or 256,g[7+i*14] or 256) for i in range(count)}
assert {(16,16),(32,32),(48,48),(256,256)}.issubset(sizes),sizes
print(f'PE native assets verified: icon group with {count} sizes {sorted(sizes)}, version metadata present.')

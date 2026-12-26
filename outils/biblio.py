"""Bibliothèque LDraw -> pieces.bin (texte allégé, sans motifs imprimés ni autocollants).
Format : u32 taille de l'index, index JSON compressé (zlib), puis blocs zlib."""
import os,re,json,zlib,struct,sys,lzma
R='ldraw/';F={}
def num(t):
    try:
        v=round(float(t),5);s=('%.5f'%v).rstrip('0').rstrip('.');s='0' if s in('-0','') else s
        return s.replace('0.','.',1) if s.startswith(('0.','-0.')) else s
    except ValueError:return t
def lire(d,pre=''):
    for f in os.listdir(R+d):
        if f.lower().endswith('.dat'):
            n=(pre+f).lower();F.setdefault(n,(R+d+f))
lire('parts/');lire('parts/s/','s/');lire('p/');lire('p/48/','48/')
if os.path.isdir(R+'p/8'):lire('p/8/','8/')
T={};A={};AUT=set()
for n,f in F.items():
    o=[];h='';sub=[]
    for i,l in enumerate(open(f,encoding='utf-8',errors='replace')):
        p=l.split()
        if not p:continue
        if i==0:h=l[1:].strip()
        c=p[0]
        if c=='0':
            if len(p)>1 and p[1]=='BFC':
                w=[x for x in p[2:] if x in('CW','CCW','INVERTNEXT')]
                if w and w!=['CCW'] or 'CCW' in w and any(x.startswith('0B') for x in o):o.append('0B '+' '.join(w))
                elif 'NOCERTIFY' in p:pass
            elif len(p)>2 and p[1]=='Author:':AUT.add(re.sub(r'\s*\[.*','',' '.join(p[2:])))
        elif c=='1' and len(p)>=15:
            s=' '.join(p[14:]).lower().replace('\\','/');sub.append(s);o.append('1 '+p[1]+' '+' '.join(map(num,p[2:14]))+' '+s)
        elif c in'234':o.append(c+' '+' '.join(map(num,p[2:])))
    T[n]=(h,'\n'.join(o),sub)
def genre(n):
    h=T[n][0]
    if '/' in n or not F[n].startswith(R+'parts/'):return 'sous'
    if 'ticker' in h:return 'colle'
    if re.search('pattern',h,re.I):return 'motif'
    return 'base'
garde=[n for n in T if genre(n)=='base'];vers={}
for n in T:
    if genre(n)!='motif':continue
    m=re.match(r'(.+?)(p[a-z0-9]+|pb\d+|ps\d+)(c\d+)?\.dat$',n);c=[m[1]+(m[3] or '')+'.dat',m[1]+'.dat',m[1]+'a.dat',m[1]+'b.dat'] if m else []
    b=next((x for x in c if x in T and genre(x)=='base'),None)
    if b:vers[n]=b
    else:garde.append(n)
seuls=len([n for n in garde if genre(n)=='motif'])
vu=set();q=list(garde)
while q:
    n=q.pop()
    if n in vu or n not in T:continue
    vu.add(n);q+=T[n][2]
L=sorted(vu,key=lambda n:(genre(n)=='sous',n));B=b'';blocs=[];idx={};cur=[];t=0;deb=0
def clore():
    global cur,t
    if cur:blocs.append(zlib.compress(b''.join(cur),9));cur=[];t=0
brut=b''
for n in L:
    b=(T[n][1]+'\n').encode();brut+=b if len(brut)<2e8 else b'';d=T[n][0] if genre(n)!='sous' else ''
    idx[n]=[len(blocs),t,len(b)]+([d] if d else []);cur.append(b);t+=len(b)
    if t>400000:clore()
clore();pos=[0]
for b in blocs:pos.append(pos[-1]+len(b))
I=zlib.compress(json.dumps({'f':idx,'b':pos,'v':vers},ensure_ascii=False,separators=(',',':')).encode(),9)
os.makedirs('app/src-tauri/donnees',exist_ok=True);D='app/src-tauri/donnees/'
open(D+'pieces.bin','wb').write(struct.pack('<I',len(I))+I+b''.join(blocs))
C=[]
for l in open(R+'LDConfig.ldr',errors='replace'):
    m=re.match(r'0 !COLOUR (\S+)\s+CODE\s+(\d+)\s+VALUE\s+#(\w+)\s+EDGE\s+#(\w+)(?:\s+ALPHA\s+(\d+))?',l)
    if m:C.append([int(m[2]),m[1],m[3].lower(),int(m[5] or 255)])
json.dump(C,open(D+'couleurs.json','w'))
open(D+'auteurs.txt','w').write(', '.join(sorted(a for a in AUT if a)))
print('fichiers',len(L),'motifs repris',len(vers),'motifs seuls',seuls,'brut',len(brut)>>20,'Mo, bin',os.path.getsize(D+'pieces.bin')/2**20,'xz',len(lzma.compress(brut,preset=6))/2**20,'couleurs',len(C),'auteurs',len(AUT))

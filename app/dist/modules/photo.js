/* Trouver une pièce avec une photo. Tout le calcul se fait sur l'appareil, rien n'est envoyé ni gardé.
   1. fond de la feuille, 2. taches, 3. couleur et contour, 4. inclinaison et échelle communes, 5. comparaison avec les formes 3D de la notice. */
{
const {el}=N3D;
/* ---- outils de calcul ---- */
const NA=24,PA=15,DEG=Math.PI/180,TH=[0,7.5,15,22.5,30,37.5,45,52.5],NY=24,FOV=65;
const LIN=new Float32Array(256);for(let i=0;i<256;i++){const c=i/255;LIN[i]=c<=.04045?c/12.92:((c+.055)/1.055)**2.4}
const COS=[],SIN=[];for(let i=0;i<NA;i++){COS.push(Math.cos(i*PA*DEG));SIN.push(Math.sin(i*PA*DEG))}
const lab=(r,g,b)=>{const l=Math.cbrt(Math.max(0,.4122*r+.5363*g+.0515*b)),m=Math.cbrt(Math.max(0,.2119*r+.6807*g+.1074*b)),s=Math.cbrt(Math.max(0,.0883*r+.2817*g+.63*b));return[.2105*l+.7936*m-.0041*s,1.978*l-2.4286*m+.4506*s,.0259*l+.7828*m-.8087*s]};
/* une pièce brillante renvoie toujours un peu de blanc : les couleurs sombres paraissent plus claires en photo */
const labHex=(h,b=0)=>lab(...[0,2,4].map(i=>LIN[parseInt(h.slice(i,i+2),16)]*.96+b));
const mediane=a=>{const b=Float32Array.from(a).sort();return b.length?b[b.length>>1]:0};
/* rend la main à la page toutes les 24 ms ; « stop » interrompt tout */
let halte=0,stop=false;const souffle=async()=>{if(stop)throw new Error('stop');const t=performance.now();if(t-halte<24)return;await new Promise(r=>setTimeout(r));halte=performance.now()};
/* premier harmonique retiré : le contour ne dépend plus de l'endroit où est la pièce */
function centrer(h,o,d){let m=0,a=0,b=0;for(let i=0;i<NA;i++){const v=h[o+i];m+=v;a+=v*COS[i];b+=v*SIN[i]}a*=2/NA;b*=2/NA;for(let i=0;i<NA;i++)d[i]=h[o+i]-a*COS[i]-b*SIN[i];return[a,b]}

/* ---- formes de référence, calculées depuis la 3D ---- */
function extremes(P){ // sommets utiles à l'enveloppe
 const s=new Set,n=P.length/3,K=420;for(let k=0;k<K;k++){const y=1-2*(k+.5)/K,r=Math.sqrt(1-y*y),a=k*2.399963,x=r*Math.cos(a),z=r*Math.sin(a);let m=-1e9,j=0;for(let i=0;i<n;i++){const v=P[3*i]*x+P[3*i+1]*y+P[3*i+2]*z;if(v>m+1e-6){m=v;j=i}}s.add(j)}
 const o=[],vu=new Set;for(const i of s){const p=[P[3*i],P[3*i+1],P[3*i+2]],k=p.map(v=>Math.round(v*200)).join();if(!vu.has(k)){vu.add(k);o.push(p)}}return o}
const moins=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],croix=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],sca=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],unit=a=>{const l=Math.hypot(...a)||1;return[a[0]/l,a[1]/l,a[2]/l]};
function enveloppe(E){ // enveloppe convexe, points très légèrement bougés pour éviter les cas plats
 let g=7;const al=()=>((g=g*16807%2147483647)/2147483647-.5)*4e-4,p=E.map(v=>[v[0]+al(),v[1]+al(),v[2]+al()]),n=p.length;let a=0,b=0,c=0,d=0,m=-1;
 for(let i=1;i<n;i++)if(p[i][0]<p[a][0])a=i;for(let i=0;i<n;i++){const l=Math.hypot(...moins(p[i],p[a]));if(l>m){m=l;b=i}}m=-1;for(let i=0;i<n;i++){const l=Math.hypot(...croix(moins(p[b],p[a]),moins(p[i],p[a])));if(l>m){m=l;c=i}}
 const N0=croix(moins(p[b],p[a]),moins(p[c],p[a]));m=-1;for(let i=0;i<n;i++){const l=Math.abs(sca(N0,moins(p[i],p[a])));if(l>m){m=l;d=i}}
 const ce=[0,1,2].map(k=>(p[a][k]+p[b][k]+p[c][k]+p[d][k])/4),face=(i,j,k)=>{let N=unit(croix(moins(p[j],p[i]),moins(p[k],p[i])));if(sca(N,moins(ce,p[i]))>0){[j,k]=[k,j];N=N.map(v=>-v)}return{v:[i,j,k],N,h:sca(N,p[i])}};
 let F=[face(a,b,c),face(a,b,d),face(a,c,d),face(b,c,d)];const mis=new Set([a,b,c,d]);
 for(let i=0;i<n;i++){if(mis.has(i))continue;const vu=F.filter(f=>sca(f.N,p[i])>f.h+1e-9);if(!vu.length)continue;const ar=new Map;for(const f of vu)for(let q=0;q<3;q++){const x=f.v[q],y=f.v[(q+1)%3],k=x<y?x*1e4+y:y*1e4+x;ar.set(k,ar.has(k)?null:[x,y])}const S=new Set(vu);F=F.filter(f=>!S.has(f));for(const e of ar.values())if(e)F.push(face(e[0],e[1],i))}
 let V=0,G=[0,0,0];for(const f of F){const[x,y,z]=f.v.map(i=>moins(p[i],ce)),v=Math.abs(sca(x,croix(y,z)));V+=v;for(let k=0;k<3;k++)G[k]+=v*(x[k]+y[k]+z[k])/4}
 const J=[];for(const f of F){const q=J.find(q=>sca(q.N,f.N)>.9994);if(q)q.h=Math.max(q.h,f.h);else J.push({N:f.N,h:f.h})}
 const u=[...new Set(F.flatMap(f=>f.v))].map(i=>E[i]);return{F:J,c:G.map((v,k)=>v/V+ce[k]),u}}
function poses(E){ // façons de tenir posé sur la table, avec leur fréquence
 const H=enveloppe(E),C=new Float32Array(H.F.length),K=240,D=H.F.map(f=>f.h-sca(f.N,H.c));
 const suite=H.F.map((f,i)=>{const q=[0,1,2].map(k=>H.c[k]+f.N[k]*D[i]);let m=1e-3,j=-1;H.F.forEach((e,k)=>{const o=sca(e.N,q)-e.h;if(k!==i&&o>m){m=o;j=k}});return j});
 for(let k=0;k<K;k++){const y=1-2*(k+.5)/K,r=Math.sqrt(1-y*y),a=k*2.399963,d=[r*Math.cos(a),y,r*Math.sin(a)];let m=1e9,i=0;H.F.forEach((f,j)=>{const c=sca(f.N,d);if(c>1e-6&&D[j]/c<m){m=D[j]/c;i=j}});for(let q=0;q<60&&suite[i]>=0;q++)i=suite[i];C[i]++}
 let o=H.F.map((f,i)=>({N:f.N,p:C[i]/K})).filter(x=>x.p>.012).sort((a,b)=>b.p-a.p).slice(0,9);const base=o.find(x=>x.N[1]<-.999);o.forEach(x=>x.p*=base?.5:1);if(base)base.p+=.5;return{P:o,u:H.u}}
function versBas(n){ // rotation qui met n vers le bas
 const c=-n[1];if(c<-.99999)return[1,0,0,0,-1,0,0,0,-1];const v=[n[2],0,-n[0]].map(x=>x),k=1/(1+c),x=v[0],z=v[2];/* axe = n × (0,-1,0) */
 return[1-k*z*z,-z,k*x*z,z,1-k*(x*x+z*z),-x,k*x*z,x,1-k*x*x]}
/* modèles : pour chaque forme, pose, inclinaison de vue et rotation, la « largeur » de la pièce dans 24 directions */
function modele(q){const E=extremes(q.P),{P,u}=poses(E),n=u.length;return P.map(({N,p})=>{const R=versBas(N),V=new Float32Array(n*3);u.forEach((e,i)=>{for(let k=0;k<3;k++)V[3*i+k]=R[3*k]*e[0]+R[3*k+1]*e[1]+R[3*k+2]*e[2]});
  const T=TH.map(t=>{const ct=Math.cos(t*DEG),st=Math.sin(t*DEG),H=new Float32Array(NY*NA),h=new Float32Array(NA),d=new Float32Array(NA),nn=new Float32Array(NY);
   for(let y=0;y<NY;y++){const c=Math.cos(y*2*Math.PI/NY),s=Math.sin(y*2*Math.PI/NY);h.fill(-1e9);for(let i=0;i<n;i++){const X=V[3*i]*c+V[3*i+2]*s,Z=-V[3*i]*s+V[3*i+2]*c,Y=V[3*i+1]*st-Z*ct;for(let a=0;a<NA;a++){const w=X*COS[a]+Y*SIN[a];if(w>h[a])h[a]=w}}
    centrer(h,0,d);let q=0;for(let a=0;a<NA;a++)q+=d[a]*d[a];H.set(d,y*NA);nn[y]=q}return{H,nn}});
  return{R,p,T,V,base:N[1]<-.999}})}

/* ---- trouver les pièces sur la photo ---- */
function flou(a,W,H,r){const b=new Float32Array(a.length),n=2*r+1;for(let y=0;y<H;y++){let s=0,o=y*W;for(let x=-r;x<=r;x++)s+=a[o+Math.min(W-1,Math.max(0,x))];for(let x=0;x<W;x++){b[o+x]=s/n;s+=a[o+Math.min(W-1,x+r+1)]-a[o+Math.max(0,x-r)]}}
 const c=new Float32Array(a.length),s=new Float32Array(W);for(let y=-r;y<=r;y++){const o=Math.min(H-1,Math.max(0,y))*W;for(let x=0;x<W;x++)s[x]+=b[o+x]}for(let y=0;y<H;y++){const o=y*W,p=Math.min(H-1,y+r+1)*W,q=Math.max(0,y-r)*W;for(let x=0;x<W;x++){c[o+x]=s[x]/n;s[x]+=b[p+x]-b[q+x]}}return c}
function resoudre(A,b,n){for(let i=0;i<n;i++){let p=i;for(let j=i+1;j<n;j++)if(Math.abs(A[j*n+i])>Math.abs(A[p*n+i]))p=j;if(p!==i){for(let k=0;k<n;k++){const t=A[i*n+k];A[i*n+k]=A[p*n+k];A[p*n+k]=t}const t=b[i];b[i]=b[p];b[p]=t}const d=A[i*n+i]||1e-9;for(let j=i+1;j<n;j++){const f=A[j*n+i]/d;if(!f)continue;for(let k=i;k<n;k++)A[j*n+k]-=f*A[i*n+k];b[j]-=f*b[i]}}
 for(let i=n-1;i>=0;i--){let s=b[i];for(let k=i+1;k<n;k++)s-=A[i*n+k]*b[k];b[i]=s/(A[i*n+i]||1e-9)}return b}
/* image {w,h,d:RGBA} → fond, distance au fond */
async function fondre(I){const k=Math.max(1,Math.ceil(Math.max(I.w,I.h)/800)),W=Math.floor(I.w/k),H=Math.floor(I.h/k),C=[0,1,2].map(()=>new Float32Array(W*H));
 for(let y=0;y<H;y++)for(let x=0;x<W;x++)for(let c=0;c<3;c++){let s=0;for(let j=0;j<k;j++)for(let i=0;i<k;i++)s+=LIN[I.d[((y*k+j)*I.w+x*k+i)*4+c]];C[c][y*W+x]=s/k/k+.002}
 await souffle();const L=C.map(c=>c.map(Math.log)),lum=new Float32Array(W*H);for(let i=0;i<W*H;i++)lum[i]=.25*L[0][i]+.65*L[1][i]+.1*L[2][i];
 let bru=0;for(let i=0;i<W*H;i+=7)if(C[0][i]>.985&&C[1][i]>.985&&C[2][i]>.985)bru+=7/W/H;
 // teinte la plus présente, en préférant le clair et le centre
 const B=new Map;let tot=0;for(let y=2;y<H;y+=4)for(let x=2;x<W;x+=4){const i=y*W+x,q=[0,1,2].map(c=>Math.round(L[c][i]/.22)),w=1-.6*Math.max(Math.abs(x/W-.5),Math.abs(y/H-.5))*2;tot+=w;for(let a=-1;a<=1;a++){const K=(q[0]+a)*1e6+(q[1]+a)*1e3+q[2]+a;B.set(K,(B.get(K)||0)+w)}}
 let best=-1,ref=null;for(const[K,w]of B){const b=((K+500)%1e3+1e3)%1e3-500,g0=Math.round((K-b)/1e3),g=((g0+500)%1e3+1e3)%1e3-500,r=Math.round((g0-g)/1e3),l=Math.exp(.22*(.25*r+.65*g+.1*b)),s=w/tot;if(s<.1)continue;const v=s*(.35+l);if(v>best){best=v;ref=[r*.22,g*.22,b*.22]}}
 if(!ref)ref=[0,1,2].map(c=>mediane(L[c]));await souffle();
 // surface douce ajustée au papier (lumière plus forte d'un côté)
 let S=[0,1,2].map(c=>[ref[c],0,0,0,0,0]),base=(x,y)=>{const u=x/W*2-1,v=y/H*2-1;return[1,u,v,u*u,u*v,v*v]},f=(s,q)=>s[0]+s[1]*q[1]+s[2]*q[2]+s[3]*q[3]+s[4]*q[4]+s[5]*q[5],part=0;
 for(const tol of[.42,.34,.26,.2,.15,.12,.1]){const n=6,A=new Float64Array(36),b=[0,1,2].map(()=>new Float64Array(6));let m=0,t=0;for(let y=1;y<H;y+=4)for(let x=1;x<W;x+=4){const i=y*W+x,q=base(x,y);t++;if([0,1,2].some(c=>Math.abs(L[c][i]-f(S[c],q))>tol))continue;m++;for(let a=0;a<6;a++){for(let d=0;d<6;d++)A[a*6+d]+=q[a]*q[d];for(let c=0;c<3;c++)b[c][a]+=q[a]*L[c][i]}}
  if(m<60)break;part=m/t;for(let a=1;a<6;a++)A[a*7]+=m*.004;S=b.map(z=>Array.from(resoudre(Float64Array.from(A),z,n)))}
 await souffle();const R=[],w=new Float32Array(W*H).fill(0);for(let c=0;c<3;c++){R[c]=new Float32Array(W*H)}for(let y=0;y<H;y++)for(let x=0;x<W;x++){const q=base(x,y),i=y*W+x;let ok=1;for(let c=0;c<3;c++){R[c][i]=L[c][i]-f(S[c],q);if(Math.abs(R[c][i])>.13)ok=0}w[i]=ok}
 const r=Math.round(W/16),fw=flou(flou(w,W,H,r),W,H,r);for(let c=0;c<3;c++){const z=R[c].map((v,i)=>v*w[i]),g=flou(flou(z,W,H,r),W,H,r);for(let i=0;i<W*H;i++)R[c][i]-=g[i]/(fw[i]+.03);await souffle()}
 const d=new Float32Array(W*H);for(let i=0;i<W*H;i++){const o=lab(Math.exp(R[0][i]),Math.exp(R[1][i]),Math.exp(R[2][i]));d[i]=Math.max(Math.abs(1-o[0])*(o[0]>1?.5:1),0)+2.2*Math.max(0,Math.hypot(o[1],o[2])-.012)}
 return{W,H,k,R,LL:L,d:flou(d,W,H,1),part,brule:bru,clair:Math.exp(S[0][0]*.25+S[1][0]*.65+S[2][0]*.1)}}
function composantes(m,W,H,min){const l=new Int32Array(W*H),L=[],p=new Int32Array(W*H);let n=0;for(let i=0;i<W*H;i++){if(!m[i]||l[i])continue;n++;let a=0,b=0;p[b++]=i;l[i]=n;let x0=W,x1=0,y0=H,y1=0;while(a<b){const j=p[a++],x=j%W,y=(j-x)/W;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y;if(x>0&&m[j-1]&&!l[j-1]){l[j-1]=n;p[b++]=j-1}if(x<W-1&&m[j+1]&&!l[j+1]){l[j+1]=n;p[b++]=j+1}if(y>0&&m[j-W]&&!l[j-W]){l[j-W]=n;p[b++]=j-W}if(y<H-1&&m[j+W]&&!l[j+W]){l[j+W]=n;p[b++]=j+W}}
  if(b>=min)L.push({n,a:b,x0,x1,y0,y1,px:p.slice(0,b),bord:x0<=1||y0<=1||x1>=W-2||y1>=H-2})}return L}
/* masque d'une composante, trous bouchés */
function boucher(c,W){const w=c.x1-c.x0+3,h=c.y1-c.y0+3,m=new Uint8Array(w*h);for(const j of c.px)m[((j/W|0)-c.y0+1)*w+j%W-c.x0+1]=1;const p=[0],e=new Uint8Array(w*h);e[0]=1;while(p.length){const j=p.pop(),x=j%w,y=j/w|0;for(const[a,b]of[[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(a>=0&&b>=0&&a<w&&b<h){const q=b*w+a;if(!e[q]&&!m[q]){e[q]=1;p.push(q)}}}
 let a=0;for(let i=0;i<w*h;i++){m[i]=e[i]?0:1;a+=m[i]}return{m,w,h,x:c.x0-1,y:c.y0-1,a}}
const SEUILS=[.07,.095,.125,.155,.19,.23,.275,.33,.4,.5];
async function decouper(Z){const{W,H,d}=Z,min=Math.max(26,W*H*7e-5);
 const pente=(M)=>{let s=0,n=0;const{m,w,h}=M;for(let y=1;y<h-1;y++)for(let x=1;x<w-1;x++){const i=y*w+x;if(!m[i]||(m[i-1]&&m[i+1]&&m[i-w]&&m[i+w]))continue;const X=Math.min(W-3,Math.max(2,x+M.x)),Y=Math.min(H-3,Math.max(2,y+M.y)),j=Y*W+X;s+=Math.min(.5,Math.hypot(d[j+2]-d[j-2],d[j+2*W]-d[j-2*W]));n++}return s/(n||1)};
 const niv=[];for(const s of SEUILS){const m=new Uint8Array(W*H);for(let i=0;i<W*H;i++)m[i]=d[i]>s?1:0;const C=composantes(m,W,H,min);niv.push(C);await souffle()}
 let coupees=0;const prendre=(c,k)=>{ // meilleure découpe dans cette branche : bord le plus net
  const M=c.bord?null:boucher(c,W),moi=M?{q:pente(M),L:[{...M,s:SEUILS[k]}],a:M.a}:null;let fils=[];if(k+1<niv.length){fils=niv[k+1].filter(e=>e.x0>=c.x0&&e.x1<=c.x1&&e.y0>=c.y0&&e.y1<=c.y1&&c.set.has(e.px[0]))}
  fils=fils.map(e=>{e.set=new Set(e.px);return prendre(e,k+1)}).filter(Boolean);const a=fils.reduce((s,f)=>s+f.a,0);if(!moi)return fils.length?{q:9,L:fils.flatMap(f=>f.L),a}:null;
  if(fils.length&&a>.5*moi.a){const q=fils.reduce((s,f)=>s+f.a*f.q,0)/a;if(q>moi.q*1.06)return{q,L:fils.flatMap(f=>f.L),a}}return moi};
 const o=[];for(const c of niv[0]){c.set=new Set(c.px);const r=prendre(c,0);if(r)o.push(...r.L.map(m=>({...m,q:pente(m)})));else if(c.bord&&c.a<W*H*.03)coupees++;await souffle()}
 return{L:o.filter(m=>m.a>=min&&m.q>.035),coupees}}
/* ---- mesurer chaque pièce trouvée ---- */
const LISTE_P=[0,5,10,15,20,25,30,35,40,46];
/* repère de l'appareil photo pour une inclinaison donnée : direction de vue et axes propres à un point de la photo */
function repere(Z,cx,cy,K){const p=K.p,q=(K.r||0)*DEG,f=(K.f||1)*Math.max(Z.W,Z.H)/2/Math.tan(FOV/2*DEG),N=[Math.sin(q)*Math.cos(p*DEG),Math.sin(p*DEG),Math.cos(q)*Math.cos(p*DEG)],r=unit([(cx-Z.W/2)/f,-(cy-Z.H/2)/f,-1]),v=r.map(x=>-x),c=Math.max(.2,sca(v,N));let e2=[0,1,2].map(k=>N[k]-c*v[k]);if(Math.hypot(...e2)<.02)e2=[0,1,0].map((x,k)=>x-v[1]*v[k]);e2=unit(e2);const e1=croix(e2,v),D=1/c,wx=Z.W/2,wy=Z.H/2;
 return{t:Math.acos(Math.min(1,c))/DEG,xy:(x,y)=>{const a=(x-wx)/f,b=-(y-wy)/f,k=D/-(a*v[0]+b*v[1]-v[2]);return[k*(a*e1[0]+b*e1[1]-e1[2]),k*(a*e2[0]+b*e2[1]-e2[2])]},px:(X,Y)=>{const q=[0,1,2].map(k=>r[k]*D+X*e1[k]+Y*e2[k]);return[-q[0]/q[2]*f+wx,q[1]/q[2]*f+wy]}}}
function mesurer(Z,M){ // couleur, contour et variantes de découpe d'une tache
 const{W,H,d,R}=Z,{w,h}=M,at=(x,y)=>(Math.min(H-1,Math.max(0,y+M.y)))*W+Math.min(W-1,Math.max(0,x+M.x)),V=[];for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(M.m[y*w+x])V.push(d[at(x,y)]);V.sort();V.sort((a,b)=>a-b);const fort=V[V.length*.7|0];
 const coul=m=>{const L=[],A=[],B=[];for(let y=2;y<h-2;y++)for(let x=2;x<w-2;x++){const i=y*w+x;if(!m[i]||!m[i-2]||!m[i+2]||!m[i-2*w]||!m[i+2*w])continue;const j=at(x,y);if(d[j]<.6*fort)continue;const o=lab(.85*Math.exp(R[0][j]),.85*Math.exp(R[1][j]),.85*Math.exp(R[2][j]));L.push(o[0]);A.push(o[1]);B.push(o[2])}if(L.length<5)return null;const s=Float32Array.from(L).sort();return[s[s.length*.6|0],mediane(A),mediane(B)]};
 const c=coul(M.m)||[.5,0,0],ch=Math.hypot(c[1],c[2]);M.c=c;M.fort=fort;
 const alt=[M.m];const essai=f=>{const m=new Uint8Array(w*h);for(let y=1;y<h-1;y++)for(let x=1;x<w-1;x++)if(M.m[y*w+x]&&f(at(x,y),y*w+x))m[y*w+x]=1;const C=composantes(m,w,h,20).sort((a,b)=>b.a-a.a)[0];if(!C)return;const B=boucher(C,w),o=new Uint8Array(w*h);let n=0;for(let y=1;y<B.h-1;y++)for(let x=1;x<B.w-1;x++)if(B.m[y*B.w+x]){o[(y+B.y)*w+x+B.x]=1;n++}if(n<.3*M.a)return;if(alt.every(q=>{let e=0;for(let i=0;i<w*h;i++)e+=q[i]^o[i];return e>.035*n}))alt.push(o)};
 essai(j=>d[j]>.55*fort);essai(j=>d[j]>.75*fort);if(ch>.045)essai(j=>{const o=lab(Math.exp(R[0][j]),Math.exp(R[1][j]),Math.exp(R[2][j]));return(o[1]*c[1]+o[2]*c[2])/ch>.4*ch||o[0]<.45});
 // ombre : on y entre depuis le papier sans franchir de bord net. Valeur = plus petit « pire saut » pour atteindre chaque point
 const G=new Float32Array(w*h),pa=new Float32Array(w*h).fill(9),S=[[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[],[]];for(let y=0;y<h;y++)for(let x=0;x<w;x++){const j=at(x,y),X=j%W,Y=j/W|0,a=Y*W,x1=Math.min(W-1,X+1),x0=Math.max(0,X-1),y1=Math.min(H-1,Y+1)*W,y0=Math.max(0,Y-1)*W;G[y*w+x]=Math.hypot(d[a+x1]-d[a+x0],d[y1+X]-d[y0+X]);if(!M.m[y*w+x]){pa[y*w+x]=0;S[0].push(y*w+x)}}
 for(let q=0;q<26;q++)for(let z=0;z<S[q].length;z++){const i=S[q][z];if(pa[i]*100>=q+1)continue;const x=i%w,y=i/w|0;for(const j of[x?i-1:i,x<w-1?i+1:i,y?i-w:i,y<h-1?i+w:i]){const v=Math.max(pa[i],Math.min(.25,G[j]));if(v<pa[j]-1e-6){pa[j]=v;S[Math.max(q,Math.min(25,v*100|0))].push(j)}}}
 M.passe=pa;const pi=[];for(let i=0;i<w*h;i++)if(M.m[i])pi.push(pa[i]);pi.sort((a,b)=>a-b);M.net=Math.max(.05,pi[pi.length*.8|0]||.05);const alt0=essaiP=>{const m=new Uint8Array(w*h);for(let i=0;i<w*h;i++)m[i]=M.m[i]&&pa[i]>essaiP?1:0;return m};
 for(const z of[.65,.35]){const m=alt0(M.net*z);essai((j,i)=>m[i])}
 M.bords=alt.map(m=>{const P=[];for(let y=0;y<h;y++){let a=-1,b=-1;for(let x=0;x<w;x++)if(m[y*w+x]){if(a<0)a=x;b=x}if(a>=0)P.push([a,y],[a,y+1],[b+1,y],[b+1,y+1])}return P.map(([x,y])=>[x+M.x,y+M.y])});M.alt=alt;M.cx=M.x+w/2;M.cy=M.y+h/2;M.ch=ch;return M}
function largeurs(rep,B){const h=new Float32Array(NA).fill(-1e9),d=new Float32Array(NA);for(const[x,y]of B){const[X,Y]=rep.xy(x,y);for(let a=0;a<NA;a++){const v=X*COS[a]+Y*SIN[a];if(v>h[a])h[a]=v}}const o=centrer(h,0,d);let n=0;for(const v of d)n+=v*v;return{d,n,o}}
const ecartC=(c,r)=>{const l=c[0]-r[0],a=c[1]-r[1],b=c[2]-r[2];return Math.min(12,l*l/(2*.055*.055)+(a*a+b*b)/(2*.018*.018))};
/* inclinaison et échelle communes à toute la photo : chaque pièce vote */
const PASB=.018,NB=260,B0=Math.log(6);
async function caler(Z,L,B){const K=[];for(const p of LISTE_P){const tot=new Float32Array(NB);for(const M of L){const rep=repere(Z,M.cx,M.cy,{p}),ti=Math.min(TH.length-1,Math.round(rep.t/7.5)),v=new Float32Array(NB);for(const bo of M.bords){const b=largeurs(rep,bo);
    for(const G of B.formes){const wc=G.cc[M.i];if(wc<.003)continue;for(const P of G.poses){const T=P.T[ti],w=wc*Math.pow(P.p,.35);for(let y=0;y<NY;y++){let s=0;const o=y*NA;for(let a=0;a<NA;a++)s+=b.d[a]*T.H[o+a];if(s<=0)continue;const e=1-s*s/(b.n*T.nn[y]);if(e>.02)continue;const q=Math.round((Math.log(s/b.n)-B0)/PASB);if(q<1||q>=NB-1)continue;const z=w*Math.exp(-e/.0022);if(z>v[q])v[q]=z;if(z*.8>v[q-1])v[q-1]=z*.8;if(z*.8>v[q+1])v[q+1]=z*.8}}}}
   for(let q=0;q<NB;q++)tot[q]+=Math.log(.02+v[q]);await souffle()}
  for(let q=1;q<NB-1;q++)if(tot[q]>=tot[q-1]&&tot[q]>=tot[q+1])K.push({p,s:Math.exp(B0+q*PASB),v:tot[q]-p*p*.0004-6*Math.max(0,Math.log(13)-B0-q*PASB)})}
 K.sort((a,b)=>b.v-a.v);const o=[];for(const k of K){if(o.length>=8)break;if(o.every(z=>Math.abs(Math.log(z.s/k.s))>.09||Math.abs(z.p-k.p)>12))o.push(k)}return o}
/* petite image redressée de la pièce, pour comparer point par point */
const GS=56;
function redresser(Z,M,rep){let x0=1e9,x1=-1e9,y0=1e9,y1=-1e9;for(const[x,y]of M.bords[0]){const[X,Y]=rep.xy(x,y);x0=Math.min(x0,X);x1=Math.max(x1,X);y0=Math.min(y0,Y);y1=Math.max(y1,Y)}const g=Math.max(x1-x0,y1-y0)/(GS-8),ox=(x0+x1)/2-g*GS/2,oy=(y0+y1)/2+g*GS/2,n=GS*GS,{I,k,W,H,R}=Z;
 const u=new Float32Array(n),v=new Float32Array(n),lu=new Float32Array(n),dd=new Float32Array(n),fort=M.fort,chro=M.ch>.045;
 for(let y=0;y<GS;y++)for(let x=0;x<GS;x++){const[px,py]=rep.px(ox+(x+.5)*g,oy-(y+.5)*g),i=y*GS+x,fx=Math.min(I.w-2,Math.max(0,px*k-.5)),fy=Math.min(I.h-2,Math.max(0,py*k-.5)),X=fx|0,Y=fy|0,a=fx-X,b=fy-Y,q=(Y*I.w+X)*4,j=Math.min(H-1,Math.max(0,py|0))*W+Math.min(W-1,Math.max(0,px|0)),c=[0,1,2].map(c=>((LIN[I.d[q+c]]*(1-a)+LIN[I.d[q+4+c]]*a)*(1-b)+(LIN[I.d[q+I.w*4+c]]*(1-a)+LIN[I.d[q+I.w*4+4+c]]*a)*b+.002)/Math.exp(Z.L[c][j]-R[c][j]));
  const o=lab(...c),d=Math.abs(1-o[0])*(o[0]>1?.5:1)+2.2*Math.max(0,Math.hypot(o[1],o[2])-.012),mx=px-M.x,my=py-M.y,dans=mx>=0&&my>=0&&mx<M.w&&my<M.h&&M.m[(my|0)*M.w+(mx|0)];dd[i]=dans||d<.1?d:d*.5;lu[i]=.25*c[0]+.65*c[1]+.1*c[2];
  let ch=chro?Math.max(0,(o[1]*M.c[1]+o[2]*M.c[2])/M.ch/M.ch):0; // part de couleur vive
  let sur=chro?Math.max(ch>.5?1:ch*1.6,o[0]<.4?1:0):Math.max(0,Math.min(1,(d-.12)/Math.max(.12,fort*.8-.12)));if(!dans)sur*=.4;u[i]=dans?.12+.88*sur:.3*sur; /* coût si la pièce ne couvre pas ce point */
  let nu=1-Math.max(0,Math.min(1,(d-.045)/.09));if(chro)nu=Math.max(nu,.75*(1-sur));else if(fort>.42)nu=Math.max(nu,.8*Math.max(0,Math.min(1,(fort*.62-d)/(fort*.3))));if(dans){const sh=Math.max(0,Math.min(1,(M.passe[(my|0)*M.w+(mx|0)]/M.net-.2)/.45));u[i]*=.3+.7*sh;nu=Math.max(nu,.6*(1-sh))}v[i]=nu /* coût si la pièce couvre ce point */}
 const G=new Float32Array(n);let gm=0;for(let y=1;y<GS-1;y++)for(let x=1;x<GS-1;x++){const i=y*GS+x;G[i]=Math.hypot(dd[i+1]-dd[i-1],dd[i+GS]-dd[i-GS])}const G2=new Float32Array(n);for(let y=1;y<GS-1;y++)for(let x=1;x<GS-1;x++){const i=y*GS+x;let m=0;for(let a=-1;a<=1;a++)for(let b=-1;b<=1;b++)m=Math.max(m,G[i+a*GS+b]);G2[i]=m}
 const g0=Math.max(.06,.55*fort);for(let i=0;i<n;i++)G2[i]=Math.min(1,G2[i]/g0);const Gi=new Float32Array(n),lb=flou(lu,GS,GS,1);for(let y=1;y<GS-1;y++)for(let x=1;x<GS-1;x++){const i=y*GS+x;Gi[i]=Math.hypot(lb[i+1]-lb[i-1],lb[i+GS]-lb[i-GS])/(lb[i]+.03)}const f=Float32Array.from(Gi).sort();return{g,ox,oy,u,v,lu,G:G2,Gi}}
/* dessine la forme de référence dans la petite image */
const tz=new Float32Array(GS*GS),tid=new Int32Array(GS*GS);let TV=new Float32Array(3e4);
function dessiner(q,R,yaw,t,ech,ox,oy){const n=q.P.length/3,c=Math.cos(yaw),s=Math.sin(yaw),ct=Math.cos(t*DEG),st=Math.sin(t*DEG);if(TV.length<n*3)TV=new Float32Array(n*3);const A=[R[0]*c+R[6]*s,R[1]*c+R[7]*s,R[2]*c+R[8]*s],Zz=[-R[0]*s+R[6]*c,-R[1]*s+R[7]*c,-R[2]*s+R[8]*c],Y=[0,1,2].map(k=>R[3+k]*st-Zz[k]*ct),V=[0,1,2].map(k=>R[3+k]*ct+Zz[k]*st),P=q.P;
 for(let i=0;i<n;i++){const a=P[3*i],b=P[3*i+1],d=P[3*i+2];TV[3*i]=(A[0]*a+A[1]*b+A[2]*d)*ech+ox;TV[3*i+1]=oy-(Y[0]*a+Y[1]*b+Y[2]*d)*ech;TV[3*i+2]=V[0]*a+V[1]*b+V[2]*d}
 tz.fill(-1e9);tid.fill(-1);const I=q.I;for(let k=0;k<I.length;k+=3){const a=3*I[k],b=3*I[k+1],d=3*I[k+2],x0=TV[a],y0=TV[a+1],x1=TV[b],y1=TV[b+1],x2=TV[d],y2=TV[d+1],D=(x1-x0)*(y2-y0)-(x2-x0)*(y1-y0);if(Math.abs(D)<1e-5)continue;
  const X0=Math.max(0,Math.ceil(Math.min(x0,x1,x2)-.5)),X1=Math.min(GS-1,Math.floor(Math.max(x0,x1,x2)-.5)),Y0=Math.max(0,Math.ceil(Math.min(y0,y1,y2)-.5)),Y1=Math.min(GS-1,Math.floor(Math.max(y0,y1,y2)-.5)),z0=TV[a+2],z1=TV[b+2]-z0,z2=TV[d+2]-z0,i1=1/D;
  for(let y=Y0;y<=Y1;y++)for(let x=X0;x<=X1;x++){const X=x+.5-x0,W=y+.5-y0,u=(X*(y2-y0)-(x2-x0)*W)*i1,v=((x1-x0)*W-X*(y1-y0))*i1;if(u<-1e-4||v<-1e-4||u+v>1.0001)continue;const z=z0+u*z1+v*z2,i=y*GS+x;if(z>tz[i]){tz[i]=z;tid[i]=k}}}
 return{A,Y,V}}
function noter(C){let s=0,n=0,e=0,m=0;for(let y=1;y<GS-1;y++)for(let x=1;x<GS-1;x++){const i=y*GS+x;if(tid[i]>=0){n++;s+=C.v[i];if(tid[i-1]<0||tid[i+1]<0||tid[i-GS]<0||tid[i+GS]<0){e+=C.G[i];m++}}else s+=C.u[i]}return{s:s/(n+20),e:1-e/(m||1),n}}
/* le relief explique-t-il les clairs et les sombres de la photo ? */
function relief(C,q,B){const n=6,A=new Float64Array(n*n),b=new Float64Array(n),f=new Float64Array(n),Q=q.Q,I=q.I;let m=0,s=0,ss=0;const X=[],mu=[];for(let y=2;y<GS-2;y++)for(let x=2;x<GS-2;x++){const i=y*GS+x;if(tid[i]<0||C.v[i]>.5||tid[i-1]<0||tid[i+1]<0||tid[i-GS]<0||tid[i+GS]<0)continue;m++;mu.push(C.lu[i])}if(m<25)return[1,1];mu.sort((a,b)=>a-b);const md=mu[m>>1]+.01,rows=[];
 for(let y=2;y<GS-2;y++)for(let x=2;x<GS-2;x++){const i=y*GS+x;if(tid[i]<0||C.v[i]>.5||tid[i-1]<0||tid[i+1]<0||tid[i-GS]<0||tid[i+GS]<0)continue;const k=tid[i],a=3*I[k],c=3*I[k+1],d=3*I[k+2];let N=[Q[a]+Q[c]+Q[d],Q[a+1]+Q[c+1]+Q[d+1],Q[a+2]+Q[c+2]+Q[d+2]];const l=Math.hypot(...N)||1;let nx=sca(N,B.A)/l,ny=sca(N,B.Y)/l,nz=sca(N,B.V)/l;if(nz<0){nx=-nx;ny=-ny;nz=-nz}
  let h=0,c1=0;for(const[u,w]of[[2,0],[-2,0],[0,2],[0,-2]]){const j=i+u+w*GS;if(tid[j]>=0){h+=Math.max(-.6,Math.min(.6,tz[j]-tz[i]));c1++}}h/=c1||1;const v=Math.min(2.2,C.lu[i]/md);f[0]=1;f[1]=nx;f[2]=ny;f[3]=nz;f[4]=Math.max(0,h);f[5]=Math.max(0,-h);for(let p=0;p<n;p++){for(let r=0;r<n;r++)A[p*n+r]+=f[p]*f[r];b[p]+=f[p]*v}rows.push(v,...f);s+=v;ss+=v*v}
 for(let p=1;p<n;p++)A[p*n+p]+=.02*m+.5;resoudre(A,b,n);let r=0;for(let i=0;i<rows.length;i+=7){let v=rows[i];for(let p=0;p<n;p++)v-=b[p]*rows[i+1+p];r+=Math.min(.6,v*v)}return[Math.sqrt(r/m),Math.sqrt(Math.max(0,ss/m-(s/m)**2))]}
/* les arêtes visibles à l'intérieur (tenons, trous, rainures) tombent-elles au bon endroit ? */
function aretes(C,q){const Q=q.Q,I=q.I;let a=0,na=0,b=0,nb=0;for(let y=3;y<GS-3;y++)for(let x=3;x<GS-3;x++){const i=y*GS+x;if(tid[i]<0||tid[i-2]<0||tid[i+2]<0||tid[i-2*GS]<0||tid[i+2*GS]<0)continue;let m=0;for(const j of[i-1,i+1,i-GS,i+GS]){if(Math.abs(tz[j]-tz[i])>.12)m=1;else if(tid[j]!==tid[i]){const p=3*I[tid[i]],r=3*I[tid[j]];if(Q[p]*Q[r]+Q[p+1]*Q[r+1]+Q[p+2]*Q[r+2]<.7)m=1}}const g=Math.min(1,C.Gi[i]/.35);if(m){a+=g;na++}else{b+=g;nb++}}
 const n=na+nb||1;return[(a+.25)/(na+1),(b+.25)/(nb+1),na/n]}
/* comparer une tache à toutes les formes, pour un calage donné */
async function comparer(Z,M,B,K,maxi=34){const rep=repere(Z,M.cx,M.cy,K),tb=rep.t/7.5,ti=Math.min(TH.length-1,Math.round(tb)),L=[];const bs=M.bords.map(b=>largeurs(rep,b)),S=K.s;
 for(const G of B.formes){const cc=-Math.log(G.cc[M.i]+1e-6);if(cc>9)continue;G.poses.forEach((P,pi)=>{const T=P.T[ti],R=[];for(let y=0;y<NY;y++){let m=1e9,q=0;bs.forEach((b,bi)=>{let e=0;const o=y*NA;for(let a=0;a<NA;a++){const z=S*b.d[a]-T.H[o+a];e+=z*z}e/=T.nn[y];if(e<m){m=e;q=bi}});R.push([m,y,q])}R.sort((a,b)=>a[0]-b[0]);const r=R[0],r2=R.find(x=>Math.min(Math.abs(x[1]-r[1]),NY-Math.abs(x[1]-r[1]))>1);
   const pr=-Math.log(P.p);L.push({G,P,pi,e1:r[0],y:r[1],b:r[2],c0:Math.min(8,r[0]/.004)+.5*cc+.3*pr});if(r2&&r2[0]<r[0]+.012)L.push({G,P,pi,e1:r2[0],y:r2[1],b:r2[2],c0:Math.min(8,r2[0]/.004)+.5*cc+.3*pr+.1})})}
 L.sort((a,b)=>a.c0-b.c0);const C=redresser(Z,M,rep),T=[],vuG=new Map,ech=1/(S*C.g);
 for(const x of L){const n=vuG.get(x.G.k)||0;if(n>2)continue;vuG.set(x.G.k,n+1);T.push(x);if(T.length>=maxi)break}
 const eval1=(x,yaw,dx,dy)=>{x.B=dessiner(x.G.q,x.P.R,yaw,rep.t,ech,x.ox+dx,x.oy+dy);const r=noter(C);r.f=r.s+.25*r.e;return r};
 for(const x of T){await souffle();x.yaw=x.y*2*Math.PI/NY;const q=x.G.q,b=bs[x.b]; // place la pièce : centre des deux contours
  dessiner(q,x.P.R,x.yaw,rep.t,ech,0,0);const h=new Float32Array(NA).fill(-1e9),n=q.P.length;for(let i=0;i<n;i+=3)for(let a=0;a<NA;a++){const v=TV[i]*COS[a]-TV[i+1]*SIN[a];if(v>h[a])h[a]=v}const o=centrer(h,0,new Float32Array(NA));x.ox=(b.o[0]-C.ox)/C.g-o[0];x.oy=(C.oy-b.o[1])/C.g+o[1];x.r=eval1(x,x.yaw,0,0)}
 T.sort((a,b)=>a.r.f*9+.3*a.c0-b.r.f*9-.3*b.c0);const F=[],vF=new Map;for(const x of T){const n=vF.get(x.G.k)||0;if(n>1)continue;vF.set(x.G.k,n+1);F.push(x);if(F.length>15)break}
 for(const x of F){await souffle();let dy=0,dx=0,w=x.yaw;for(const pas of[7*DEG,3*DEG]){for(const[a,b,c]of[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]){const k=pas>.1?1.6:.8,r=eval1(x,w+a*pas,dx+b*k,dy+c*k);if(r.f<x.r.f){x.r=r;w+=a*pas;dx+=b*k;dy+=c*k}}}x.yaw=w;eval1(x,w,dx,dy);x.rel=relief(C,x.G.q,x.B);x.ar=aretes(C,x.G.q)}
 const vus=new Map;for(const x of F){const f=[x.r.s,x.r.e,x.rel[0],x.rel[1],Math.min(.05,x.e1),-Math.log(x.P.p),x.ar[2]*(1-x.ar[0]),(1-x.ar[2])*x.ar[1]],v=note(f);if(!vus.has(x.G.k)||vus.get(x.G.k).v>v)vus.set(x.G.k,{G:x.G,v,f,x})}return{L:[...vus.values()].sort((a,b)=>a.v-b.v),C}}
const POIDS=[5.5,4.7,4.3,0,250,.53,4.5,5.6,.76,.56];
const note=f=>{let s=0;for(let i=0;i<8;i++)s+=POIDS[i]*f[i];return s};
/* affiner l'inclinaison et l'échelle avec les pièces déjà bien reconnues */
function affiner(Z,L,K,R){const A=[];R.forEach((r,i)=>{const x=r.L[0];if(x&&x.v<9)A.push({M:L[i],x:x.x,y:x.x.yaw})});if(A.length<3)return null;
 const err=k=>{let s=0;for(const a of A){const rep=repere(Z,a.M.cx,a.M.cy,k),b=largeurs(rep,a.M.bords[a.x.b]),V=a.x.P.V,n=V.length,ct=Math.cos(rep.t*DEG),st=Math.sin(rep.t*DEG),h=new Float32Array(NA),d=new Float32Array(NA);let m=1e9;for(const u of[-5,-2.5,0,2.5,5]){const c=Math.cos(a.y+u*DEG),w=Math.sin(a.y+u*DEG);h.fill(-1e9);for(let i=0;i<n;i+=3){const X=V[i]*c+V[i+2]*w,Y=V[i+1]*st-(-V[i]*w+V[i+2]*c)*ct;for(let q=0;q<NA;q++){const v=X*COS[q]+Y*SIN[q];if(v>h[q])h[q]=v}}centrer(h,0,d);let e=0,t=0;for(let q=0;q<NA;q++){const z=k.s*b.d[q]-d[q];e+=z*z;t+=d[q]*d[q]}m=Math.min(m,e/t)}s+=Math.min(.012,m)}return s/A.length+((k.r||0)**2+(k.p-K.p)**2*.3)*4e-6+((k.f||1)-1)**2*.01};
 let k={p:K.p,s:K.s,r:0,f:1},v=err(k);const v0=v;for(const g of[1,.5,.25])for(let t=0;t<3;t++){let ok=0;for(const[dp,ds,dr,df]of[[4,0,0,0],[-4,0,0,0],[4,-.05,0,0],[-4,.05,0,0],[0,.03,0,0],[0,-.03,0,0],[0,0,4,0],[0,0,-4,0],[0,.08,0,.08],[0,-.08,0,-.08]]){const n={p:Math.max(0,Math.min(50,k.p+dp*g)),s:k.s*(1+ds*g),r:k.r+dr*g,f:k.f*(1+df*g)};if(n.f<.75||n.f>1.35)continue;const e=err(n);if(e<v){v=e;k=n;ok=1}}if(!ok)break}
 return v<v0*.97?k:null}
/* tout enchaîner */
async function analyser(I,B,avance=()=>{}){const Z=await fondre(I);Z.I=I;Z.L=Z.LL;avance(.15);const D=await decouper(Z);D.vues=D.L.length;if(D.L.length>40)D.L=D.L.sort((a,b)=>b.a-a.a).slice(0,40);const L=[];for(const M of D.L){L.push(Object.assign(mesurer(Z,M),{i:L.length}));await souffle()}for(const G of B.formes){G.cc=new Float32Array(L.length);L.forEach((M,i)=>{let m=99;for(const r of G.refs)m=Math.min(m,ecartC(M.c,B.coul[r.c]));G.cc[i]=Math.exp(-m)})}avance(.3);
 let K=L.length?await caler(Z,L,B):[];const peu=L.length<5;K=K.filter(k=>k.v>K[0].v-(peu?4:6)).slice(0,peu?7:3);avance(.45);const E=[];let fait=0;
 const passe=async k=>{let v=0;const R=[];for(const M of L){const r=await comparer(Z,M,B,k);R.push(r);r.m=Math.min(...r.L.map(x=>x.v+POIDS[8]*-Math.log(x.G.cc[M.i]+1e-5)),9);v+=r.m;await souffle();avance(.45+.55*(++fait)/(L.length*(K.length+1)))}return{k,v,R}};
 for(const k of K)E.push(await passe(k));E.sort((a,b)=>(a.v-.5*a.k.v)-(b.v-.5*b.k.v));if(E[0]){const k=affiner(Z,L,E[0].k,E[0].R);if(k){const e=await passe(k);if(e.v<E[0].v+1)E.unshift(e)}}
 // chaque proposition retient aussi à quel point le reste de la photo est d'accord avec cette échelle
 const N=E.map(e=>e.v-.5*(E.length>1&&!e.k.v?E[1].k.v:e.k.v)),P=L.map((M,i)=>{const w=E.map((e,j)=>N[j]-e.R[i].m),b=Math.min(...w),V=new Map;E.forEach((e,j)=>e.R[i].L.forEach(x=>{const v=x.v+w[j]-b,a=V.get(x.G.k);if(!a||v<a.v)V.set(x.G.k,{...x,v,plus:w[j]-b})}));const C=[];for(const x of V.values())for(const q of x.G.refs)C.push({ref:q.r,k:x.G.k,f:x.f,cc:ecartC(M.c,B.coul[q.c]),x:x.x,v:x.v+POIDS[8]*ecartC(M.c,B.coul[q.c])-POIDS[9]*Math.log(q.n)});return C.sort((a,b)=>a.v-b.v)});
 return{Z,D,L,K,E,P}}
const $=N3D.$;
/* ---- écran ---- */
const css=el('style');css.textContent=`
.photo-in{display:grid;gap:18px;max-width:640px;margin:0 auto}.photo-in p{margin:0;font-size:18px}.photo-es{display:inline-block;border:1px solid var(--mut);border-radius:6px;padding:1px 8px;font-size:14px;font-weight:600;color:var(--mut)}
.photo-as{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px;margin:0;padding:0;list-style:none}.photo-as li{display:grid;gap:8px;justify-items:center;align-content:start;text-align:center;line-height:1.3}.photo-as svg{width:100%;max-width:130px;height:auto;background:light-dark(#eef1f2,#20272a);border-radius:10px}
.photo-ac{display:flex;flex-wrap:wrap;gap:10px}.photo-ac button{min-height:56px;font-size:18px;flex:1 1 220px}.photo-in small,.photo-dt{color:var(--mut);font-size:15px;line-height:1.4}.photo-in ul.photo-li{margin:0;padding-left:20px;display:grid;gap:4px;color:var(--mut);font-size:15px}
.photo-ms{border:2px solid var(--red);border-radius:10px;padding:10px 14px;margin:0;font-weight:600}.photo-ms.doux{border:1px solid var(--line);font-weight:400}
.photo-ba{height:14px;border-radius:7px;background:var(--line);overflow:hidden}.photo-ba i{display:block;height:100%;width:0;background:var(--red)}.photo-tr{display:grid;gap:12px;max-width:640px;margin:0 auto;font-size:18px}.photo-tr canvas,.photo-tr video{display:block;width:100%;height:auto;max-height:58dvh;object-fit:contain;border-radius:10px;background:#0002}
.photo-ht{display:flex;flex-wrap:wrap;gap:8px;margin-bottom:12px}.photo-ht [aria-pressed=true]{background:var(--ink);color:var(--bg);border-color:var(--ink)}.photo-ht button:last-child{margin-left:auto}
.photo-ch{display:flex;gap:8px;overflow-x:auto;padding:3px;margin:0 -3px 10px;scrollbar-width:thin}.photo-ch button{flex:none;display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;align-items:center;text-align:left;padding:6px 10px 6px 6px;width:240px;font-weight:400;line-height:1.25}.photo-ch .i{width:52px;height:52px}.photo-ch button[aria-pressed=true]{outline:3px solid var(--red);outline-offset:-2px}.photo-ch small{color:var(--mut);display:block}.photo-ch b{display:block}.photo-ch .photo-au{width:auto;grid-template-columns:1fr;font-weight:600;padding:6px 16px}
.photo-gr{display:grid;grid-template-columns:minmax(0,1.7fr) minmax(270px,1fr);gap:18px;align-items:start}.photo-im{position:relative;border-radius:10px;overflow:hidden;width:100%}.photo-im canvas{display:block;width:100%;height:auto}
.photo-im button{position:absolute;transform:translate(-50%,-50%);padding:0;min-height:0;background:none;border:0;border-radius:14px}.photo-im button::before{content:"";position:absolute;inset:0;margin:auto;width:var(--w);height:var(--h);border:3px solid #fff;border-radius:12px;box-shadow:0 0 0 2px #15191b,inset 0 0 0 1px #15191b}.photo-im button span{position:absolute;left:calc(50% - var(--w)/2 - 8px);top:calc(50% - var(--h)/2 - 12px);min-width:26px;height:26px;border-radius:13px;background:#15191b;color:#fff;font:700 15px/26px system-ui,sans-serif;text-align:center;padding:0 6px;box-shadow:0 0 0 2px #fff}
.photo-im button.oui::before{border:5px solid #e0211c;box-shadow:0 0 0 2px #fff,inset 0 0 0 2px #fff}.photo-im button.oui span{background:#c51a16}.photo-im button.non{opacity:0}.photo-im button.non:focus-visible{opacity:1}.photo-im button.moy::before{border-style:dashed}
.photo-pa{display:grid;gap:10px}.photo-pa h3{font:700 20px/1.2 "Red Hat Display",system-ui,sans-serif;margin:0}.photo-pa p{margin:0}.photo-pr{display:grid;grid-template-columns:72px minmax(0,1fr);gap:4px 12px;align-items:center;border:1px solid var(--line);border-radius:10px;padding:8px}.photo-pr:first-of-type{border:2px solid var(--ink)}.photo-pr .i{width:72px;height:72px}.photo-pr b{display:block;font-size:17px;line-height:1.25}.photo-pr small{display:block;color:var(--mut);font-size:14px}.photo-pr em{font-style:normal;font-weight:600;font-size:15px}.photo-pr em.fort{color:var(--ok)}.photo-pr div.photo-bo{grid-column:1/-1;display:flex;flex-wrap:wrap;gap:6px}.photo-bo button{padding:6px 12px;font-size:15px;flex:1}
.photo-ou{display:grid;grid-template-columns:auto minmax(0,1fr);gap:12px;align-items:center;border:1px solid var(--line);border-radius:10px;padding:10px 12px;font-weight:400;text-align:left}.photo-ou i{font:700 18px/34px system-ui,sans-serif;width:34px;height:34px;border-radius:50%;background:#c51a16;color:#fff;text-align:center}
.photo-re{display:grid;gap:8px;margin-bottom:12px}.photo-re input{width:100%}.photo-rl{display:grid;grid-template-columns:repeat(auto-fill,minmax(230px,1fr));gap:8px;max-height:min(46dvh,380px);overflow:auto;grid-auto-rows:max-content;align-content:start}.photo-rl button{display:grid;grid-template-columns:52px minmax(0,1fr);gap:10px;align-items:center;text-align:left;padding:6px;font-weight:400;line-height:1.25}.photo-rl .i{width:52px;height:52px}.photo-rl small{display:block;color:var(--mut)}
@media(max-width:820px){.photo-gr{grid-template-columns:minmax(0,1fr);gap:12px}.photo-in p{font-size:17px}.photo-as{gap:8px}.photo-as li{font-size:15px}.photo-ht{gap:4px}.photo-ht button{flex:1 1 auto;padding:6px 4px;font-size:15px}.photo-ht button:last-child{margin:0}.photo-im button span{min-width:20px;height:20px;font-size:12px;line-height:20px;padding:0 4px;left:calc(50% - var(--w)/2 - 6px);top:calc(50% - var(--h)/2 - 9px)}}
.photo-ti{display:flex;gap:12px;align-items:center}.photo-ti canvas{width:72px;height:72px;border-radius:8px;flex:none}.photo-ch .photo-vu{color:var(--ok);font-weight:600}`;
document.head.append(css);
const app=(p,...e)=>{p.append(...e);return p},bouton=(t,f,c)=>{const b=el('button',c||'',t);b.type='button';b.onclick=f;return b};
const dessin=s=>{const d=el('div');d.innerHTML='<svg viewBox="0 0 100 74" aria-hidden="true">'+s+'</svg>';return d.firstChild};
let F=null,photo=null,res=null,mode='ou',cible=null,choisie=-1,flux=null,cours=null,nPhoto=0,infos={},modeles=null,modPour='';
const piece=r=>infos[r]||[r,'Pièce','','',1],blanche=r=>/^blanc$/i.test(piece(r)[3]);
const TRES=.8,MOYEN=.35,mot=p=>p>=TRES?'Très ressemblante':p>=MOYEN?'Peut-être':'Moins probable';
const couperFlux=()=>{flux?.getTracks().forEach(t=>t.stop());flux=null};
async function arreter(){stop=true;couperFlux();const c=cours;if(c)try{await c}catch(e){}stop=false}
function fermer(){nPhoto++;arreter();if(photo){photo.width=photo.height=1;photo=null}res=null;modeles=null;modPour='';cible=null;TV=new Float32Array(3e4);removeEventListener('paste',coller);F.corps.replaceChildren()}
function ouvrir(ref){const n=N3D.notice();if(!n||n.type!=='notice'||!n.pret3d)return;infos={};n.pieces.forEach(p=>infos[p[0]]=p);F??=N3D.fenetre({id:'photo-f',titre:'Trouver une pièce avec une photo',fermer});F.dlg.fermer=fermer;cible=typeof ref==='string'?ref:null;mode='ou';removeEventListener('paste',coller);addEventListener('paste',coller);
 if(!F.pose){F.pose=1;F.dlg.addEventListener('dragover',e=>{e.preventDefault()});F.dlg.addEventListener('drop',e=>{e.preventDefault();const f=[...e.dataTransfer.files].find(f=>f.type.startsWith('image/'));if(f)lire(f)})}
 accueil();F.ouvrir()}
function coller(e){if(!F.dlg.open)return;const f=[...(e.clipboardData?.items||[])].find(i=>i.type.startsWith('image/'))?.getAsFile();if(f){e.preventDefault();lire(f)}}
const entree=cam=>{const i=el('input');i.type='file';i.accept='image/*';if(cam)i.capture='environment';i.hidden=true;i.onchange=()=>{const f=i.files[0];i.value='';if(f)lire(f)};return i};
const doigt=()=>matchMedia('(pointer:coarse)').matches;
function accueil(msg){const b=el('div','photo-in'),i1=entree(true),i2=entree(false),web=!doigt()&&!!navigator.mediaDevices?.getUserMedia;
 const f='<path d="M14 12h72v50H14z" fill="#fff" stroke="#8b9499" stroke-width="1.500"/>',p='<g stroke="#15191b" stroke-width="1.300"><path d="M24 22h16v10H24z" fill="#c51a16"/><circle cx="64" cy="28" r="7" fill="#0a57c2"/><path d="M28 44h8v12h-8z" fill="#5a6166"/><path d="M52 45h24v7H52z" fill="#f1bb20"/></g>';
 const li=(s,t)=>app(el('li'),dessin(s),el('span','',t));
 const au=el('p');app(au,el('span','photo-es','Essai'),' Étalez des pièces, prenez une photo, et je vous dis où est la pièce que vous cherchez.');
 app(b,au);if(msg)app(b,Object.assign(el('p','photo-ms',msg),{role:'alert'}));
 app(b,app(el('ul','photo-as'),li(f,'Une feuille blanche, sans dessin'),li(f+p,'5 à 25 pièces qui ne se touchent pas'),li(f+p.replace('<g','<g opacity=".45"')+'<rect x="37" y="16" width="26" height="42" rx="4" fill="#15191b" stroke="#fff" stroke-width="1.500"/><circle cx="50" cy="25" r="4" fill="#86b4cf"/>','La photo se prend d\'en haut, avec de la lumière')));
 const pr=bouton('Prendre une photo',()=>web?webcam(i1):i1.click(),'rg'),ch=bouton('Choisir une image',()=>i2.click());app(b,app(el('div','photo-ac'),pr,ch,i1,i2));
 if(!doigt())app(b,el('small','','Vous pouvez aussi coller une image ou la déposer dans cette fenêtre.'));
 app(b,el('p','photo-ms doux','La photo reste sur cet appareil. Elle n\'est ni envoyée ni enregistrée, et elle est oubliée quand vous fermez cette fenêtre.'));
 app(b,app(el('ul','photo-li'),el('li','','Je peux me tromper. Regardez toujours si la pièce est vraiment la bonne.'),el('li','','Je confonds souvent une tuile et une plaque de même taille, ou deux gris proches.'),el('li','','Je vois mal les pièces blanches sur une feuille blanche. Pour elles, prenez une feuille de couleur unie.')));
 F.corps.replaceChildren(b);F.corps.scrollTop=0}
async function webcam(repli){const t=++nPhoto,b=el('div','photo-tr'),v=el('video');v.muted=true;v.playsInline=true;v.setAttribute('aria-label','Image de la caméra');const s=el('p','','Autorisez la caméra dans votre navigateur.');s.setAttribute('role','status');const pr=bouton('Prendre la photo',()=>{const c=el('canvas'),k=Math.min(1,1600/Math.max(v.videoWidth,v.videoHeight));c.width=v.videoWidth*k;c.height=v.videoHeight*k;c.getContext('2d').drawImage(v,0,0,c.width,c.height);couperFlux();etudier(c)},'rg');pr.disabled=true;
 app(b,s,v,app(el('div','photo-ac'),pr,bouton('Annuler',()=>{nPhoto++;couperFlux();accueil()})));F.corps.replaceChildren(b);
 try{const f=await navigator.mediaDevices.getUserMedia({video:{width:{ideal:1920},facingMode:'environment'}});if(t!==nPhoto){f.getTracks().forEach(x=>x.stop());return}flux=f;v.srcObject=f;await v.play();s.textContent='Tenez la caméra au-dessus des pièces.';pr.disabled=false;pr.focus()}
 catch(e){if(t===nPhoto){couperFlux();accueil('La caméra ne marche pas ici. Prenez la photo avec un téléphone, puis utilisez « Choisir une image ».')}}}
async function lire(f){const t=++nPhoto;await arreter();if(t!==nPhoto)return;let im;try{im=await createImageBitmap(f,{imageOrientation:'from-image'})}catch(e){try{im=await createImageBitmap(f)}catch(e){accueil('Je n\'arrive pas à ouvrir cette image. Essayez avec une photo JPEG ou PNG.');return}}
 if(t!==nPhoto){im.close();return}const k=Math.min(1,1600/Math.max(im.width,im.height)),c=el('canvas');c.width=Math.max(1,Math.round(im.width*k));c.height=Math.max(1,Math.round(im.height*k));const x=c.getContext('2d',{willReadFrequently:true});x.imageSmoothingQuality='high';x.drawImage(im,0,0,c.width,c.height);im.close();etudier(c)}
async function etudier(c){const t=++nPhoto;await arreter();if(t!==nPhoto)return;if(photo&&photo!==c)photo.width=photo.height=1;photo=c;res=null;choisie=-1;
 const b=el('div','photo-tr'),s=el('p','','J\'apprends les formes des pièces…'),ba=el('div','photo-ba'),i=el('i');s.setAttribute('role','status');ba.setAttribute('role','progressbar');ba.setAttribute('aria-label','Avancement');ba.setAttribute('aria-valuemin',0);ba.setAttribute('aria-valuemax',100);app(ba,i);const va=v=>{const p=Math.round(v*100);i.style.width=p+'%';ba.setAttribute('aria-valuenow',p)};va(0);
 app(b,s,ba,app(el('div','photo-ac'),bouton('Annuler',()=>{nPhoto++;arreter();accueil()})),c);F.corps.replaceChildren(b);F.corps.scrollTop=0;
 cours=(async()=>{const B=await apprendre(v=>va(v*.3));s.textContent='Je regarde la photo…';let d=c.getContext('2d',{willReadFrequently:true}).getImageData(0,0,c.width,c.height).data;const A=await analyser({w:c.width,h:c.height,d},B,v=>va(.3+.7*v));d=null;return resumer(A)})();
 let r;try{r=await cours}catch(e){if(t===nPhoto&&e.message!=='stop'){console.error('photo',e);accueil('La photo n\'a pas pu être lue. Essayez encore.')}return}finally{if(t===nPhoto)cours=null}
 if(t!==nPhoto)return;res=r;if(r.grave){accueil(r.grave);return}cadrer();montrer()}
async function apprendre(av){const n=N3D.notice();if(modeles&&modPour===n.id)return modeles;const par=new Map,B={formes:[],coul:{}};for(const k in n.G3.hex)B.coul[k]=labHex(n.G3.hex[k],.011);let i=0;for(const p of n.pieces){const k=n.G3.ref[p[0]];if(!k||!B.coul[p[3]])continue;let g=par.get(k);if(!g){const q=N3D.trois.geo(p[0]);g={k,q,refs:[],poses:modele(q)};if(!g.poses.length)continue;par.set(k,g);B.formes.push(g)}g.refs.push({r:p[0],c:p[3],n:p[4]});av(++i/n.pieces.length);await souffle()}modeles=B;modPour=n.id;return B}
/* ne garder que ce qui sert à l'écran */
function resumer({Z,D,L,P}){const o={W:Z.W,H:Z.H,L:[],av:[],grave:''};if(Z.brule>.5)o.grave='La photo est trop claire : je ne vois plus le bord des pièces. Éteignez le flash ou baissez la lumière.';else if(Z.clair<.05)o.grave='La photo est trop sombre. Allumez une lampe et recommencez.';else if(Z.part<.3)o.grave='Le fond est trop chargé. Posez les pièces sur une feuille blanche, sans dessin, qui remplit la photo.';else if(!L.length)o.grave=D.coupees?'Les pièces touchent le bord de la photo. Reculez un peu et recommencez.':'Je ne vois pas de pièce sur cette photo. Éloignez les pièces du bord et rapprochez-vous un peu.';
 L.forEach((M,i)=>{const C=P[i],m=C[0]?C[0].v:99;let s=0;C.forEach(c=>s+=c.p=Math.exp(m-c.v));C.forEach(c=>c.p/=s);const doute=m>8?.45:m>6?.75:1;o.L.push({x:M.cx,y:M.cy,w:M.w,h:M.h,doute:m>9.5,C:C.slice(0,60).map(c=>({ref:c.ref,p:c.p*doute}))})});
 const ord=o.L.map((m,i)=>i).sort((a,b)=>Math.round(o.L[a].y/o.H*5)-Math.round(o.L[b].y/o.H*5)||o.L[a].x-o.L[b].x);o.L=ord.map(i=>o.L[i]);
 if(D.vues>40)o.av.push('Il y a trop de pièces : je n\'ai regardé que les 40 plus grandes. Mettez-en 25 au plus.');if(D.coupees)o.av.push('Une pièce est coupée par le bord de la photo : je ne la compte pas.');if(o.L.length<4)o.av.push('Avec 5 pièces ou plus sur la photo, je mesure mieux les tailles.');if(o.L.filter(m=>m.doute).length>o.L.length*.4)o.av.push('Je reconnais mal cette photo. Vérifiez que les pièces ne se touchent pas et que la feuille est bien éclairée.');return o}
/* agrandir la partie de la photo où sont les pièces */
function cadrer(){const k=photo.width/res.W,m=.05*res.W,x0=Math.max(0,Math.min(...res.L.map(p=>p.x-p.w/2))-m),y0=Math.max(0,Math.min(...res.L.map(p=>p.y-p.h/2))-m),x1=Math.min(res.W,Math.max(...res.L.map(p=>p.x+p.w/2))+m),y1=Math.min(res.H,Math.max(...res.L.map(p=>p.y+p.h/2))+m);let w=x1-x0,h=y1-y0,x=x0,y=y0;if(h<w*.6){h=Math.min(res.H,w*.6);y=Math.max(0,Math.min(res.H-h,(y0+y1-h)/2))}if(w<h*.9){w=Math.min(res.W,h*.9);x=Math.max(0,Math.min(res.W-w,(x0+x1-w)/2))}
 const c=el('canvas');c.width=Math.round(w*k);c.height=Math.round(h*k);c.getContext('2d').drawImage(photo,x*k,y*k,w*k,h*k,0,0,c.width,c.height);photo.width=photo.height=1;photo=c;res.W=w;res.H=h;res.L.forEach(p=>{p.x-=x;p.y-=y})}
/* étapes qui ont besoin d'une pièce */
function sert(ref){const n=N3D.notice(),f=new Set(N3D.etat().faites),t=n.etapes.filter(e=>e[2].some(p=>p[0]===ref)).map(e=>e[0]),r=t.filter(x=>!f.has(x));const l=a=>a.length>3?a.slice(0,3).join(', ')+'…':a.length>1?a.slice(0,-1).join(', ')+' et '+a.at(-1):a[0];return{n:r[0],t:r.length?(r.length>1?'Prochaines étapes : ':'Prochaine étape : ')+l(r):t.length?'Déjà posée : étape'+(t.length>1?'s ':' ')+l(t):''}}
const texte=r=>{const p=piece(r),d=el('span');app(d,el('b','',p[1]),el('small','',[p[2],p[3]].filter(Boolean).join(', ')));return d};
const vue=r=>Math.max(0,...res.L.map(m=>m.C.find(c=>c.ref===r)?.p||0));
function montrer(){const n=N3D.notice(),et=n.etapes[N3D.etat().cur-1],reste=[...new Set((et?.[2]||[]).map(p=>p[0]))].filter(r=>infos[r]);const liste=cible&&!reste.includes(cible)?[cible,...reste]:reste;if(!cible)cible=liste.find(r=>vue(r)>=.2)||liste.find(r=>vue(r)>.06)||liste[0]||null;
 const c=F.corps,t=el('div','photo-ht'),b1=bouton('Où est ma pièce ?',()=>{mode='ou';maj()}),b2=bouton('C\'est quoi ?',()=>{mode='quoi';maj()});app(t,b1,b2,bouton('Autre photo',()=>accueil()));
 const ch=el('div','photo-ch');ch.setAttribute('role','group');ch.setAttribute('aria-label','Pièce à chercher');const re=el('div','photo-re');re.hidden=true;
 const puce=r=>{const b=bouton('',()=>{cible=r;maj()});b.dataset.r=r;const x=texte(r);if(vue(r)>.06)x.append(el('small','photo-vu','Vue sur la photo ?'));app(b,N3D.vignette(r),x);return b};liste.forEach(r=>app(ch,puce(r)));
 const au=bouton('Une autre pièce',()=>{re.hidden=!re.hidden;au.setAttribute('aria-expanded',!re.hidden);if(!re.hidden){remplir();inp.focus()}},'photo-au');au.setAttribute('aria-expanded','false');app(ch,au);
 const inp=el('input');inp.type='search';inp.placeholder='Chercher : plaque 1x2 noir';inp.setAttribute('aria-label','Chercher une pièce de la notice');const rl=el('div','photo-rl');app(re,inp,rl);
 const net=s=>s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'').replace(/×/g,'x');const remplir=()=>{const m=net(inp.value).split(/\s+/).filter(Boolean);const o=n.pieces.filter(p=>{const z=net(p[1]+' '+p[2]+' '+p[3]);return m.every(x=>z.includes(x))});rl.replaceChildren(...o.slice(0,40).map(p=>{const b=bouton('',()=>{if(!ch.querySelector('[data-r="'+CSS.escape(p[0])+'"]'))ch.prepend(puce(p[0]));cible=p[0];re.hidden=true;au.setAttribute('aria-expanded','false');ch.scrollLeft=0;maj()});app(b,N3D.vignette(p[0]),texte(p[0]));return b}));if(!o.length)rl.replaceChildren(el('p','','Aucune pièce avec ces mots.'))};inp.oninput=remplir;
 const g=el('div','photo-gr'),im=el('div','photo-im'),pa=el('div','photo-pa');pa.setAttribute('aria-live','polite');photo.setAttribute('role','img');photo.setAttribute('aria-label','Votre photo, '+N3D.pl(res.L.length,'pièce')+' vue'+(res.L.length>1?'s':''));app(im,photo);im.style.maxWidth='calc(64dvh * '+(photo.width/photo.height).toFixed(3)+')';
 const bs=res.L.map((m,i)=>{const b=bouton('',()=>{mode='quoi';choisie=i;maj();if(innerWidth<=820)pa.scrollIntoView({block:'nearest'})}),w=(m.w+14)/res.W*100,h=(m.h+14)/res.H*100;b.style.left=m.x/res.W*100+'%';b.style.top=m.y/res.H*100+'%';b.pc=[w,h];app(b,el('span','',i+1));app(im,b);return b});
 const taille=()=>{if(!photo)return;const w=im.clientWidth,h=w*photo.height/photo.width;bs.forEach(b=>{const x=Math.max(26,b.pc[0]*w/100),y=Math.max(26,b.pc[1]*h/100);b.style.setProperty('--w',x+'px');b.style.setProperty('--h',y+'px');b.style.width=Math.max(44,x)+'px';b.style.height=Math.max(44,y)+'px'})};new ResizeObserver(taille).observe(im);
 app(g,im,pa);c.replaceChildren(t);res.av.forEach(a=>app(c,Object.assign(el('p','photo-ms doux',a),{style:'margin-bottom:12px'})));app(c,ch,re,g);c.scrollTop=0;
 function maj(){b1.setAttribute('aria-pressed',mode==='ou');b2.setAttribute('aria-pressed',mode==='quoi');ch.hidden=mode!=='ou';if(mode!=='ou')re.hidden=true;ch.querySelectorAll('[data-r]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.r===cible));
  bs.forEach((b,i)=>{b.className='';const q=res.L[i].C[0];b.setAttribute('aria-label','Pièce '+(i+1)+' de la photo'+(q&&!res.L[i].doute?', peut-être '+piece(q.ref).slice(1,4).filter(Boolean).join(' '):''))});
  if(mode==='quoi'){bs.forEach((b,i)=>{b.classList.toggle('oui',i===choisie);b.setAttribute('aria-pressed',i===choisie)});quoi(pa);return}
  bs.forEach(b=>b.removeAttribute('aria-pressed'));ou(pa,bs)}
 maj()}
function ou(pa,bs){pa.replaceChildren();if(!cible){app(pa,el('h3','','Quelle pièce cherchez-vous ?'),el('p','','Touchez « Une autre pièce » pour la choisir.'));bs.forEach(b=>b.className='non');return}
 const T=res.L.map((m,i)=>({i,p:m.C.find(c=>c.ref===cible)?.p||0})).filter(x=>x.p>.06).sort((a,b)=>b.p-a.p),haut=T[0]?.p||0,V=T.filter(x=>x.p>haut*.25).slice(0,3);bs.forEach((b,i)=>{const k=V.findIndex(x=>x.i===i);b.className=k<0?'non':V[k].p>=MOYEN?'oui':'oui moy'});
 app(pa,el('h3','',!V.length?'Je ne la vois pas':V.length>1?'Regardez ces pièces':'Regardez ici'));
 if(!V.length)app(pa,el('p','',blanche(cible)?'Cette pièce est blanche. Pour la voir, posez les pièces sur une feuille de couleur unie.':'Elle n\'est peut-être pas sur cette photo. Étalez d\'autres pièces et reprenez une photo.'));
 V.forEach(x=>{const b=bouton('',()=>bs[x.i].click(),'photo-ou'),s=el('span');app(s,el('b','',mot(x.p)),el('br'),'La pièce numéro '+(x.i+1)+' de la photo');app(b,el('i','',x.i+1),s);app(pa,b)});
 if(V.length)app(pa,el('p','photo-dt','Vérifiez avec l\'image : même forme, même taille, mêmes tenons.'));const s=sert(cible);if(s.t)app(pa,el('p','photo-dt',s.t))}
function quoi(pa){pa.replaceChildren();if(choisie<0){app(pa,el('h3','','Touchez une pièce'),el('p','','Touchez une pièce entourée sur la photo. Je vous dis à quoi elle ressemble.'));return}
 const m=res.L[choisie],V=m.C.filter((c,i)=>i<3||c.p>.04).slice(0,5);const mi=el('canvas'),k=photo.width/res.W,cote=Math.max(m.w,m.h)*1.15;mi.width=mi.height=144;mi.setAttribute('aria-hidden','true');mi.getContext('2d').drawImage(photo,(m.x-cote/2)*k,(m.y-cote/2)*k,cote*k,cote*k,0,0,144,144);app(pa,app(el('div','photo-ti'),mi,el('h3','','Pièce '+(choisie+1)+' : c\'est peut-être…')));if(m.doute)app(pa,el('p','photo-ms','Je ne suis pas sûr du tout. Cette pièce en touche peut-être une autre, ou ne fait pas partie du modèle.'));
 V.forEach((c,i)=>{const d=el('div','photo-pr'),t=texte(c.ref),e=el('em',c.p>=TRES?'fort':'',i&&c.p>=MOYEN?'Peut-être aussi':!i&&c.p<MOYEN?'Pas sûr':mot(c.p)),s=sert(c.ref);t.prepend(e);if(s.t)app(t,el('small','',s.t));const bo=el('div','photo-bo');app(bo,bouton('Voir en 3D',()=>N3D.fiche(c.ref)));if(s.n)app(bo,bouton('Aller à l\'étape '+s.n,()=>{F.fermer();N3D.aller(s.n)}));app(d,N3D.vignette(c.ref),t,bo);app(pa,d)});
 const nom=V.slice(0,3).map(c=>piece(c.ref)[1]),a=r=>nom.some(x=>r.test(x));let t='';if(a(/^Tuile/)&&a(/^Plaque/))t='Une tuile est lisse dessus. Une plaque a des tenons, les petits ronds.';else if(a(/^Brique|, brique/)&&a(/^Plaque|^Tuile/))t='Une brique est trois fois plus haute qu\'une plaque.';else if(new Set(V.slice(0,2).map(c=>piece(c.ref).slice(1,3).join())).size===1&&V.length>1)t='Même forme, deux couleurs proches : comparez la pièce à une autre à la lumière du jour.';if(t)app(pa,el('p','photo-ms doux',t))}
/* depuis la fiche d'une pièce */
N3D.sur('fiche',ref=>{const d=$('dp'),n=N3D.notice();let b=d.querySelector('.photo-fi');if(!b){b=bouton('La trouver sur une photo',null,'photo-fi');b.style.cssText='width:100%;margin-top:14px';d.append(b)}b.hidden=!n||n.type!=='notice'||!n.pret3d||!!F?.dlg.open;b.onclick=()=>{d.close();ouvrir(ref)}});
N3D.outil({id:'photo',quand:'pendant',pour:['notice'],nom:'Trouver une pièce avec une photo',texte:'Essai. Photographiez vos pièces, je vous montre la bonne.',icone:'<path d="M4 10h6l2-4h8l2 4h6v16H4z"/><circle cx="16" cy="17.500" r="5"/>',si:()=>N3D.notice()?.type==='notice'&&!!N3D.notice().pret3d,action:()=>ouvrir()});
}

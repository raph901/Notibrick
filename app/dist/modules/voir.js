{ /* Couleurs faciles à reconnaître, guide des couleurs, taille réelle */
const {$,el,pl}=N3D,on=()=>!!N3D.regle('couleurs'),fr=(x,d=1)=>x.toFixed(d).replace(/\.0+$/,'').replace('.',',');
const css=el('style');css.textContent=`
.voir-pa{display:inline-grid;place-items:center;width:26px;height:26px;border-radius:7px;border:1px solid light-dark(#0005,#fff7);vertical-align:middle;flex:none;font:700 12px/1 "Red Hat Text",system-ui,sans-serif}.voir-pa svg{width:18px;height:18px;display:block}
.voir-pa.g{width:52px;height:52px;border-radius:10px;font-size:20px}.voir-pa.g svg{width:32px;height:32px}
.p small.voir-co{display:flex;align-items:center;gap:7px;margin-top:3px;color:var(--ink)}.p small.voir-lo{color:var(--ink);font-variant-numeric:tabular-nums}
.voir-at{border:1px solid var(--line);border-radius:8px;padding:8px 10px;font-size:14px;line-height:1.3}.voir-at>span{display:inline-flex;align-items:center;gap:7px;margin:6px 14px 0 0;font-weight:600}
#dpd .voir-pa{margin-right:8px}.voir-fi{margin-top:14px}.voir-fi button{width:100%}
.voir-tx{max-width:62ch;margin:0 0 16px}.voir-h{font:700 20px/1.2 "Red Hat Display",system-ui,sans-serif;margin:28px 0 6px}
.voir-gr{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(250px,100%),1fr));gap:10px;margin:12px 0 0;padding:0;list-style:none}.voir-gr li{display:flex;align-items:center;gap:12px;border:1px solid var(--line);border-radius:10px;padding:10px}.voir-gr b{display:block;line-height:1.2}.voir-gr small{display:block;color:var(--mut);font-size:14px}
.voir-du{display:grid!important;grid-template-columns:1fr 1fr;gap:0!important;padding:0!important;overflow:hidden}.voir-du>span:nth-child(-n+2){height:72px;display:grid;place-items:center}.voir-du svg{width:32px;height:32px}.voir-du>b{padding:8px 10px}
#voirtaille>.dc{zoom:1!important}:root.grand #voirtaille .voir-z{zoom:1.22}
.voir-vues{display:flex;flex-wrap:wrap;gap:14px 20px;align-items:start}.voir-vues figure{margin:0;max-width:100%;flex:0 1 auto}.voir-vues figcaption,.voir-gl{font-weight:600;margin-bottom:6px}
.voir-bo{background:var(--sc);border-radius:10px;overflow-x:auto;padding:16px;max-width:100%}.voir-de{display:grid;width:max-content;min-width:190px;justify-content:start;align-items:start;gap:7px 7px}.voir-de canvas{display:block}
.voir-c{color:var(--ink);font-size:15px;font-weight:600;line-height:1.25;white-space:nowrap;font-variant-numeric:tabular-nums}.voir-ch{height:9px;border:solid var(--ink);border-width:0 2px;background:linear-gradient(var(--ink),var(--ink)) center/100% 2px no-repeat}.voir-cv{width:9px;border:solid var(--ink);border-width:2px 0;background:linear-gradient(var(--ink),var(--ink)) center/2px 100% no-repeat}
.voir-li{display:grid;gap:16px;width:max-content;min-width:100%}.voir-li>div{display:grid;gap:6px;justify-items:start}.voir-li .voir-c{display:flex;align-items:center;gap:7px}.voir-li .ici{background:var(--bg);padding:3px 9px;border-radius:7px}
.voir-gd{border-left:4px solid var(--red);padding:4px 0 4px 12px;font-weight:600;margin:0 0 14px}
.voir-re{display:grid;grid-template-columns:52px minmax(0,1fr) 52px;gap:10px;align-items:center;max-width:560px;margin-bottom:10px}.voir-re button{padding:0;font-size:26px;line-height:1;height:52px}.voir-re input{width:100%;padding:0;border:0;accent-color:var(--red);height:44px}
.voir-ca{background:var(--sc);border:2px solid var(--ink);display:grid;place-items:center;text-align:center;font-weight:600;line-height:1.3}.voir-ac{display:flex;flex-wrap:wrap;gap:8px;margin:0 0 16px}
@media(max-width:820px){.voir-at{flex:none;width:214px;align-self:center}#voirtaille>.dc,#voircouleurs>.dc{padding:12px 14px 24px}.voir-ac button{flex:1}.voir-bo{padding:14px 12px}}`;document.head.append(css);

/* ---- une couleur, un dessin : le même dessin est vide pour la couleur claire et plein pour la foncée ---- */
const F={coeur:'M12 20C5 15 3.500 12 3.500 9a4.300 4.300 0 0 1 8.500-1.300A4.300 4.300 0 0 1 20.500 9c0 3-1.500 6-8.500 11z',carre:'M5 5h14v14H5z',tri:'M12 4 21 19H3z',los:'M12 3 21 12 12 21 3 12z',goutte:'M12 2.500c4.500 5 6.500 8 6.500 11.500a6.500 6.500 0 0 1-13 0c0-3.500 2-6.500 6.500-11.500z'},
SY={'Noir':['M5 5l14 14M19 5 5 19','croix'],'Blanc':['M12 5a7 7 0 1 0 .01 0z','rond'],'Gris clair':[F.carre,'carré vide'],'Gris foncé':[F.carre,'carré plein',1],'Argent mat':[F.carre+'M5 19 19 5','carré barré'],
'Rouge':[F.coeur,'cœur vide'],'Rouge foncé':[F.coeur,'cœur plein',1],'Brun-rouge':[F.tri,'montagne vide'],'Brun foncé':[F.tri,'montagne pleine',1],'Beige':[F.los,'losange vide'],'Beige foncé':[F.los,'losange plein',1],'Bleu':[F.goutte,'goutte vide'],'Bleu foncé':[F.goutte,'goutte pleine',1],
'Azur moyen':['M3 9c3-4 6 4 9 0s6 4 9 0M3 16c3-4 6 4 9 0s6 4 9 0','vagues'],'Turquoise':['M15 4a8.500 8.500 0 1 0 5 12A8 8 0 0 1 15 4z','lune'],'Jaune':['M12 8.500a3.500 3.500 0 1 0 .01 0zM12 2v2.500M12 19.500V22M2 12h2.500M19.500 12H22M5 5l1.700 1.700M17.300 17.300 19 19M19 5l-1.700 1.700M6.700 17.300 5 19','soleil'],
'Orange':['M12 3l2.700 5.900 6.300.7-4.700 4.300 1.300 6.300L12 17l-5.600 3.200 1.300-6.300L3 9.600l6.300-.7z','étoile'],'Or perle':['M3.500 18V8l4.500 4 4-7 4 7 4.500-4v10z','couronne'],'Vert citron':['M5 19C4 9 10 5 20 4c0 10-5 16-15 15zM5 19l8-8','feuille']},
/* couleurs de la 3D choisies par le calcul : l'écart le plus petit est le plus grand possible, en vue normale et pour les trois daltonismes */
MIEUX={'Noir':'030a0d','Gris foncé':'646a6c','Gris clair':'a9acac','Blanc':'fbfcfd','Rouge foncé':'8c223d','Rouge':'db1706','Brun-rouge':'9e6449','Brun foncé':'421f00','Beige foncé':'9c936f','Beige':'e9dbae','Jaune':'ecca00','Vert citron':'b1fd70','Azur moyen':'23badd','Bleu foncé':'1f3365','Bleu':'285dce','Argent mat':'7f888e','Or perle':'e5a15a','Orange':'e57901','Turquoise':'6fe8ce'};
const sep=(h,n)=>MIEUX[n]?'#'+MIEUX[n]:h,tons=()=>{const n=N3D.notice();return n?(n.hex||n.G3?.hex||{}):{}},vrai=c=>'#'+(tons()[c]||'999999'),ecran=c=>on()?sep(vrai(c),c):vrai(c);
const lin=h=>[1,3,5].map(i=>{const c=parseInt(h.slice(i,i+2),16)/255;return c<=.04045?c/12.92:((c+.055)/1.055)**2.4});
const encre=h=>{const l=lin(h);return .2126*l[0]+.7152*l[1]+.0722*l[2]>.24?'#000':'#fff'};
function lettres(c){const o=[];for(const k of Object.keys(tons()))if(!SY[k]){const m=k.split(/[ -]+/);let s=(m[1]?m[0][0]+m[1][0]:k.slice(0,2)).toUpperCase(),i=2;while(o.some(x=>x[1]===s))s=k[0].toUpperCase()+i++;o.push([k,s])}return o.find(x=>x[0]===c)?.[1]||c.slice(0,2)}
function motif(b,c,h){b.style.background=h;b.style.color=encre(h);const s=SY[c];if(s)b.innerHTML='<svg viewBox="0 0 24 24" fill="'+(s[2]?'currentColor':'none')+'" stroke="currentColor" stroke-width="2.400" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="'+s[0]+'"/></svg>';else{b.textContent=lettres(c);b.ariaHidden='true'}return b}
const pastille=(c,h=ecran(c),g)=>motif(el('span','voir-pa'+(g?' g':'')),c,h);

/* ---- écart entre deux couleurs (CIEDE2000), en vue normale et pour les daltoniens (Machado 2009) ---- */
const DAL=[[.152286,1.052583,-.204868,.114503,.786281,.099216,-.003882,-.048116,1.051998],[.367322,.860646,-.227968,.280085,.672501,.047413,-.01182,.04294,.968881],[1.255528,-.076749,-.178779,-.078411,.930809,.147602,.004733,.691367,.3039]];
const lab=(l,m)=>{if(m)l=[0,3,6].map(i=>m[i]*l[0]+m[i+1]*l[1]+m[i+2]*l[2]);const [r,g,b]=l.map(x=>Math.min(1,Math.max(0,x))),f=x=>x>.008856?Math.cbrt(x):7.787*x+16/116,x=f((.4124564*r+.3575761*g+.1804375*b)/.95047),y=f(.2126729*r+.7151522*g+.072175*b),z=f((.0193339*r+.119192*g+.9503041*b)/1.08883);return[116*y-16,500*(x-y),200*(y-z)]};
function de([L1,a1,b1],[L2,a2,b2]){const R=Math.PI/180,p7=25**7,Cb=(Math.hypot(a1,b1)+Math.hypot(a2,b2))/2,G=1.5-.5*Math.sqrt(Cb**7/(Cb**7+p7));a1*=G;a2*=G;const c1=Math.hypot(a1,b1),c2=Math.hypot(a2,b2),z=c1*c2<1e-9,h=(a,b)=>(Math.atan2(b,a)/R+360)%360,h1=h(a1,b1),h2=h(a2,b2);let d=h2-h1;if(d>180)d-=360;else if(d<-180)d+=360;if(z)d=0;
 const H=2*Math.sqrt(c1*c2)*Math.sin(d/2*R),L=(L1+L2)/2,C=(c1+c2)/2,s=h1+h2,m=z?s:Math.abs(h1-h2)<=180?s/2:s<360?s/2+180:s/2-180,T=1-.17*Math.cos((m-30)*R)+.24*Math.cos(2*m*R)+.32*Math.cos((3*m+6)*R)-.2*Math.cos((4*m-63)*R),RT=-Math.sin(60*R*Math.exp(-(((m-275)/25)**2)))*2*Math.sqrt(C**7/(C**7+p7)),x=(c2-c1)/(1+.045*C),y=H/(1+.015*C*T);
 return Math.sqrt(((L2-L1)/(1+.015*(L-50)**2/Math.sqrt(20+(L-50)**2)))**2+x*x+y*y+RT*x*y)}
/* deux couleurs proches : presque la même teinte, ou deux couleurs sombres et ternes (le soir, elles se confondent) */
const PR={};function proches(a,b){const x=vrai(a),y=vrai(b),k=x+y;if(PR[k])return PR[k];const A=lin(x),B=lin(y),p=lab(A),q=lab(B),d=de(p,q),so=t=>t[0]<47&&Math.hypot(t[1],t[2])<50;return PR[k]={d,oui:d<18||(so(p)&&so(q)&&d<30),dal:Math.min(...DAL.map(m=>de(lab(A,m),lab(B,m))))}}
const paires=()=>{const n=Object.keys(tons()),o=[];n.forEach((a,i)=>n.slice(i+1).forEach(b=>o.push({a,b,...proches(a,b)})));return o};

/* ---- l'étape : pastilles, longueurs, attention aux couleurs proches ---- */
let vus=[];const P=()=>{const n=N3D.notice();if(n?.type!=='notice')return{};if(P.n!==n.pieces){P.n=n.pieces;P.m=Object.fromEntries(n.pieces.map(p=>[p[0],p]))}return P.m},forme=r=>N3D.notice().G3.ref[r];
/* la règle : l'étape a deux couleurs proches, et une de ses pièces existe avec la même forme dans l'autre couleur */
function attention(n){const N=N3D.notice(),I=P(),L=N.etapes[n-1][2].map(x=>I[x[0]]),C=[...new Set(L.map(p=>p[3]))];let m=null;
 C.forEach((a,i)=>C.slice(i+1).forEach(b=>{const q=proches(a,b);if(!q.oui||m&&m.d<=q.d)return;const R=L.filter(p=>(p[3]===a||p[3]===b)&&N.pieces.some(z=>z[3]===(p[3]===a?b:a)&&forme(z[0])===forme(p[0])));if(R.length)m={a,b,d:q.d,R:R.map(p=>p[0])}}));return m}
N3D.sur('piece',(b,ref)=>{vus.push(ref);const p=P()[ref];if(!p)return;const s=b.querySelector('small');if(on()&&s){s.classList.add('voir-co');s.prepend(pastille(p[3]))}const l=longueur(ref);if(l)(s?.parentNode||b).append(el('small','voir-lo',l))});
N3D.sur('etape',({n,comparer})=>{const v=vus;vus=[];if(comparer||N3D.notice()?.type!=='notice')return;const m=attention(n);if(!m||!v.some(r=>m.R.includes(r)))return;const d=el('div','voir-at','Attention, ces deux couleurs se ressemblent en vrai :');[m.a,m.b].forEach(c=>{const l=el('span');l.append(pastille(c),c);d.append(l)});$('pieces').prepend(d)});

/* ---- réglage ---- */
let av=null;
function change(){const v=on();if(v===av)return;const premier=av===null;av=v;N3D.couleur3d=v?sep:null;if(!premier||v)N3D.redessiner();if($('voircouleurs')?.open)guide()}
N3D.reglage({id:'couleurs',nom:'Couleurs faciles à reconnaître',texte:'Un petit dessin pour chaque couleur, et des couleurs plus différentes dans la 3D. Aide aussi les personnes daltoniennes.',defaut:0,change});

/* ---- guide des couleurs ---- */
let W1;
function guide(){const n=N3D.notice();if(!n)return;W1=N3D.fenetre({id:'voircouleurs',titre:'Guide des couleurs'});const Q={},c=W1.corps,nt=n.type==='notice';
 if(nt)n.pieces.forEach(p=>Q[p[3]]=(Q[p[3]]||0)+p[4]);else n.sacs.forEach(s=>s.p.forEach(([i,q])=>{const k=n.pieces[i][3];Q[k]=(Q[k]||0)+q}));
 const L=Object.entries(Q).sort((a,b)=>b[1]-a[1]),O=paires().filter(x=>Q[x.a]&&Q[x.b]),po=x=>x.d-3*Math.log2(Math.min(Q[x.a],Q[x.b])),A=O.filter(x=>x.oui).sort((x,y)=>po(x)-po(y)).slice(0,8),B=O.filter(x=>!x.oui&&x.dal<8).sort((x,y)=>x.dal-y.dal).slice(0,6),h=c.scrollTop,act=document.activeElement?.id;
 const duo=X=>{const u=el('ul','voir-gr');X.forEach(x=>{const l=el('li','voir-du');l.append(motif(el('span'),x.a,vrai(x.a)),motif(el('span'),x.b,vrai(x.b)),el('b','',x.a),el('b','',x.b));u.append(l)});return u},titre=t=>el('h3','voir-h',t);
 const o=[el('p','voir-tx','Chaque couleur a son petit dessin. Le dessin est plein quand la couleur est foncée.')];
 if(nt){const b=el('button','',on()?'Couleurs faciles : activées ✓':'Activer les couleurs faciles');b.id='voirbascule';b.ariaPressed=on();b.onclick=()=>{N3D.regler('couleurs',on()?0:1);change()};const d=el('div','voir-ac');d.append(b);o.push(d)}
 if(A.length)o.push(titre('On les confond souvent'),el('p','voir-tx','Regardez ces pièces à la lumière du jour, l\'une à côté de l\'autre.'),duo(A));
 if(B.length)o.push(titre('Difficiles si on est daltonien'),duo(B));
 const u=el('ul','voir-gr');L.forEach(([k,q])=>{const l=el('li'),d=el('span');d.append(el('b','',k),el('small','',pl(q,'pièce')+(SY[k]?', '+SY[k][1]:'')));l.append(pastille(k,vrai(k),1),d);if(nt&&on()){const e=el('small','','En 3D');e.style.cssText='white-space:nowrap;margin-left:auto;text-align:center';const z=pastille(k);z.style.margin='0 auto 2px';z.style.display='grid';e.prepend(z);l.append(e)}u.append(l)});
 o.push(titre('Toutes les couleurs'),u);c.replaceChildren(...o);W1.ouvrir();c.scrollTop=h;if(act==='voirbascule')$(act)?.focus()}
N3D.outil({id:'couleurs',quand:'avant',pour:['notice','sachets'],nom:'Guide des couleurs',texte:'Toutes les couleurs, et celles qu\'on confond.',icone:'<path d="M16 4a12 12 0 1 0 0 24c3 0 3-2 2-4s0-4 3-4h3c3 0 4-2 4-5C28 9 23 4 16 4z"/><circle cx="10" cy="15" r="1.500"/><circle cx="14" cy="9.500" r="1.500"/><circle cx="21" cy="10.500" r="1.500"/>',action:()=>{if(W1)W1.corps.scrollTop=0;guide()}});

/* ---- longueurs, lues sur la forme 3D (1 tenon = 8 mm) ---- */
const MM=8,boite=r=>{const b=N3D.trois.geo(r).b;return{x:b.max.x-b.min.x,y:b.max.y-b.min.y,z:b.max.z-b.min.z,b}};
const genre=p=>{const n=p[1].toLowerCase().replace(/^technic, /,'');return/^(engrenage|roue|poulie|pneu)/.test(n)?'rond':/^axe/.test(n)?'axe':/^(pin|connecteur \(pin)/.test(n)?'pin':/^(poutre|bras)/.test(n)?'poutre':(n.match(/^(barre|tige|tuyau|flexible|chaîne)/)||[])[1]||null};
function mesure(r){const p=P()[r],b=boite(r),l=Math.max(b.x,b.z,b.y),m=/^(\d+) L$/.exec(p[2])||/^1×(\d+)$/.exec(p[2]),n=m?+m[1]:Math.round(l);return{l,n:Math.abs(n-l)<=.2?n:0}}
function longueur(r){try{const n=N3D.notice(),p=P()[r],g=genre(p);if(!n.pret3d||!g)return'';const m=mesure(r);if(g==='rond')return fr(m.l*MM,0)+' mm de large';if(!m.n&&/ L$/.test(p[2]))return'';return(m.n?pl(m.n,'tenon')+', ':'')+fr(m.l*MM,0)+' mm'}catch(e){return''}}
/* même genre, autres longueurs : tous les axes ensemble, ou les plaques 1×4, 1×5, 1×6… */
function famille(r){const N=N3D.notice(),p=P()[r],g=genre(p),k=q=>{const h=genre(q);if(h)return h;const m=/^(\d+)×(\d+)$/.exec(q[2]);return m?q[1]+' '+Math.min(m[1],m[2]):q[0]},o=new Map();
 for(const q of [p,...N.pieces])if(k(q)===k(p)){const f=forme(q[0]);if(!o.has(f))o.set(f,{r:q[0],p:q,c:new Set(),l:g==='rond'?mesure(q[0]).l:Math.max(boite(q[0]).x,boite(q[0]).z)});if(q[1]===o.get(f).p[1])o.get(f).c.add(q[3])}
 return[...o.values()].sort((a,b)=>a.l-b.l)}

/* ---- échelle de cet écran : pixels par millimètre × 1000, une valeur par écran ---- */
const cle=()=>{const a=Math.round(screen.width),b=Math.round(screen.height);return'ecran-'+Math.min(a,b)+'x'+Math.max(a,b)+'-'+Math.round(devicePixelRatio*100)},suivi={};
const mem=()=>{const k=cle();return suivi[k]??=N3D.memoire(k,()=>{if(k===cle()&&$('voirtaille')?.open&&!enRegle)taille(REF)})};
let W2,REF='',enRegle=false,tr=0;
const fen=()=>W2=N3D.fenetre({id:'voirtaille',titre:'Taille réelle',fermer:()=>{enRegle=false}});
function regler(){enRegle=true;const w=fen(),c=w.corps,m=mem(),deja=m.lire('pxmm'),droit=innerWidth<620;let s=(deja||(matchMedia('(pointer:coarse)').matches&&devicePixelRatio>=1.5?6200:3780))/1000;w.titre('Régler la taille');w.ouvrir();
 const d=el('div','voir-re'),a=el('button','','−'),r=el('input'),z=el('button','','+'),k=el('div','voir-ca','Posez la carte ici'),ac=el('div','voir-ac'),ok=el('button','rg','C\'est la même taille');
 a.ariaLabel='Rectangle plus petit';z.ariaLabel='Rectangle plus grand';r.type='range';r.min=1.5;r.max=11;r.step=.01;r.ariaLabel='Taille du rectangle';
 const voir=()=>{r.value=s;r.setAttribute('aria-valuetext','rectangle de '+Math.round(s*85.6)+' points');const[L,H]=droit?[53.98,85.6]:[85.6,53.98];k.style.cssText='box-sizing:border-box;width:'+L*s+'px;height:'+H*s+'px;border-radius:'+3.18*s+'px'},bouge=x=>{s=Math.min(11,Math.max(1.5,Math.round(x*1000)/1000));voir()};
 r.oninput=()=>bouge(+r.value);a.onclick=()=>bouge(s-1/85.6);z.onclick=()=>bouge(s+1/85.6);d.append(a,r,z);ok.onclick=()=>{m.mettre('pxmm',Math.round(s*1000));enRegle=false;taille(REF)};ac.append(ok);if(deja){const x=el('button','','Annuler');x.onclick=()=>{enRegle=false;taille(REF)};ac.append(x)}
 const t=el('p','voir-tx voir-z','Posez une carte bancaire dans le coin en haut à gauche. Bougez le curseur : le rectangle doit être aussi large que la carte.');t.style.marginBottom='8px';
 c.replaceChildren(t,d,ac,k);c.scrollTop=0;voir();r.focus()}

/* ---- dessin exact d'une pièce, vue de dessus ou de côté ---- */
let R=null,SC,CA;
function rendu(r,vue,s){ // toile de la pièce + 6 points de marge, à s points par mm
 const T=THREE,g=boite(r),long=g.z>g.x+.01,u=s*MM,w=(long?g.z:g.x)*u,h=(vue==='dessus'?(long?g.x:g.z):g.y)*u,M=6,D=Math.max(1,Math.min(devicePixelRatio,4000/(w+2*M))),pw=Math.ceil((w+2*M)*D),ph=Math.ceil((h+2*M)*D);
 if(!R){R=new T.WebGLRenderer({antialias:true,alpha:true});R.setPixelRatio(1);R.setClearColor(0,0);SC=new T.Scene();SC.add(new T.HemisphereLight(0xffffff,0xaab2b6,.72));const k=new T.DirectionalLight(0xffffff,.45);k.position.set(-6,14,9);SC.add(k);CA=new T.OrthographicCamera()}
 R.setSize(pw,ph,false);const hw=pw/D/u/2,hh=ph/D/u/2,m=g.b.getCenter(new T.Vector3());CA.left=-hw;CA.right=hw;CA.top=hh;CA.bottom=-hh;CA.near=.1;CA.far=200;CA.up.set(0,1,0);CA.position.copy(m);
 if(vue==='dessus'){long?CA.up.set(1,0,0):CA.up.set(0,0,-1);CA.position.y+=100}else long?CA.position.x+=100:CA.position.z+=100;CA.lookAt(m);CA.updateMatrixWorld();
 const o=N3D.trois.seule({ref:r,m:new T.Matrix4()}),c=el('canvas'),e=Math.max(1,Math.round(D*1.3)),L=[];SC.add(o);c.width=pw;c.height=ph;c.style.cssText='width:'+pw/D+'px;height:'+ph/D+'px;margin:'+-M+'px';
 const trace=()=>{const im=[];o.traverse(x=>{if(x.isLineSegments)L.push(x);if(x.userData.hors)im.push(x)});R.autoClear=false;R.clear();
  for(let i=0;i<e*e;i++){CA.setViewOffset(pw,ph,i%e-(e-1)/2,(i/e|0)-(e-1)/2,pw,ph);o.traverse(x=>{if(x.isMesh)x.material.colorWrite=!i});if(i)R.clearDepth();R.render(SC,CA)}
  CA.clearViewOffset();const x=c.getContext('2d');x.clearRect(0,0,pw,ph);x.drawImage(R.domElement,0,0);return im.every(x=>x.material.map?.image)};
 const fin=()=>{SC.remove(o);o.traverse(x=>x.material?.dispose())};
 if(trace())fin();else{fin();let n=0;const t=setInterval(()=>{if(++n>20||!c.isConnected)return clearInterval(t);const y=rendu(r,vue,s);if(y.complet){clearInterval(t);c.getContext('2d').clearRect(0,0,pw,ph);c.getContext('2d').drawImage(y.c,0,0)}},400);return{c,w,h,g,long}}
 return{c,w,h,g,long,complet:1}}
const cote=(x,k)=>{const n=k||Math.round(x);return(k||Math.abs(n-x)<.03&&n?pl(n,'tenon')+', ':'')+fr(x*MM)+' mm'};
function dessin(r,vue,s){const ge=genre(P()[r]),kn=ge&&ge!=='rond'?mesure(r).n:0,x=rendu(r,vue,s),d=el('div','voir-de'),b=x.g.b,te=vue==='cote'&&Math.abs(b.max.y-.2)<.01&&b.min.y<-.1,H=vue==='dessus'?(x.long?x.g.x:x.g.z):x.g.y-(te?.2:0),v=el('div','voir-cv'),h=el('div','voir-ch'),pq=H/.4,np=Math.round(pq),pl0=!/^Technic/.test(P()[r][1])&&Math.abs(pq-np)<.02&&np>0;
 d.style.gridTemplateColumns=x.w+'px 9px auto';v.style.height=H*MM*s+'px';h.style.width=x.w+'px';v.style.marginTop=(te?.2*MM*s:0)+'px';
 const tv=el('div','voir-c',vue==='dessus'?cote(H):fr(H*MM)+' mm'),th=el('div','voir-c',cote(x.w/s/MM,kn));if(vue==='cote'&&pl0)tv.append(el('br'),np%3?pl(np,'plaque'):pl(np/3,'brique'));tv.style.alignSelf='center';th.style.gridColumn='1/-1';if(x.w>=130&&x.w<300)th.style.cssText+=';width:'+x.w+'px;text-align:center';
 d.append(x.c,v,tv,h,el('span'),el('span'),th);d.role='img';d.ariaLabel=(vue==='dessus'?'Vue de dessus, ':'Vue de côté, ')+'longueur '+cote(x.w/s/MM,kn)+(vue==='dessus'?', largeur ':', hauteur ')+tv.innerText;return{d,te,w:x.w}}
function taille(ref){REF=ref;const p=P()[ref];if(!p)return;const s=mem().lire('pxmm')/1000;if(!s)return regler();const w=fen(),c=w.corps,haut=c.scrollTop;w.titre(p[1]+(/^\d|L$/.test(p[2])?' '+p[2]:''));w.ouvrir();
 const o=[el('p','voir-tx voir-z','Posez votre pièce sur le dessin. Si elle le cache juste bien, c\'est la bonne.')],boites=[];
 const cadre=(nom,x)=>{const b=el('div','voir-bo');b.tabIndex=0;b.role='group';b.ariaLabel=nom;b.append(x);boites.push(b);return b};
 try{const v=el('div','voir-vues');for(const [q,t] of [['dessus','Vue de dessus'],['cote','Vue de côté']]){const x=dessin(ref,q,s),f=el('figure');f.append(el('figcaption','voir-z',t+(x.te?' (hauteur sans les tenons)':'')),cadre(t,x.d));v.append(f)}o.push(v);
  const L=famille(ref);if(L.length>1){const l=el('div','voir-li'),g=genre(p);L.forEach(q=>{const d=el('div'),t=el('div','voir-c'+(q.r===ref?' ici':'')),ici=q.r===ref;t.append(...[...q.c].slice(0,4).map(k=>pastille(k)),(g?q.p[2].replace(/^(\d+) L$/,(_,k)=>pl(+k,'tenon'))+(q.p[1]===p[1]?'':', '+q.p[1].replace(/^Technic, /,'')):q.p[2])+' : '+fr(q.l*MM)+' mm'+(ici?' (cette pièce)':''));const x=rendu(q.r,'dessus',s);d.append(t,x.c);x.c.style.margin='-6px';d.style.paddingBottom='6px';l.append(d)});
   o.push(el('h3','voir-h voir-z','Ne pas confondre'),el('p','voir-tx voir-z','Les autres longueurs dans ce modèle.'),cadre('Les autres longueurs',l))}}
 catch(e){console.warn(e);o.push(el('p','voir-gd','Le dessin ne s\'affiche pas sur cet appareil.'))}
 const b=el('button','','Refaire le réglage de l\'écran');b.onclick=regler;b.style.marginTop='20px';o.push(b);c.replaceChildren(...o);c.scrollTop=haut;
 if(boites[0]?.scrollWidth>boites[0]?.clientWidth+2)c.firstChild.after(el('p','voir-gd voir-z','Cette pièce est plus grande que l\'écran. Faites glisser le dessin pour voir la suite.'))}
addEventListener('resize',()=>{clearTimeout(tr);tr=setTimeout(()=>{if($('voirtaille')?.open&&!enRegle)taille(REF)},200)});
N3D.sur('fermer',()=>{for(const i of ['voirtaille','voircouleurs'])if($(i)?.open)$(i).close()});

/* ---- dans la fiche ---- */
const fi=el('div','voir-fi'),bt=el('button','','Taille réelle');fi.append(bt);$('dpd').after(fi);bt.onclick=()=>{const w=$('voirtaille');if(w)w.querySelector('.dc').scrollTop=0;taille($('dpd').dataset.t)};
new MutationObserver(()=>{const r=$('dpd').dataset.t,p=P()[r];fi.hidden=!p||!N3D.notice().pret3d;if(!p)return;const dt=[...$('dpd').children],i=dt.findIndex(x=>x.textContent==='Couleur'),d=dt[i+1];if(on()&&d&&!d.querySelector('.voir-pa'))d.prepend(pastille(p[3]));
 const l=longueur(r);if(l&&!$('dpd').querySelector('.voir-ld')){const j=dt.findIndex(x=>x.textContent==='Taille');dt[j+1]?.after(el('dt','voir-ld','Longueur'),el('dd','',l))}}).observe($('dpd'),{childList:true});
N3D.voir={pastille,attention,paires,longueur,famille,taille,guide,mesure};
}

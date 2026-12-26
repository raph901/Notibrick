/* Préparer les pièces, pièces manquantes, liste d'achat, pièces de remplacement. */
{
const {el,pl}=N3D,$=N3D.$,app=(p,...e)=>{p.append(...e);return p};
/* ---- identifiants BrickLink ---- */
const paires=s=>new Map(s.split('|').map(x=>{const i=x.lastIndexOf(':');return[x.slice(0,i),+x.slice(i+1)]}));
// code LDraw vers couleur BrickLink (modèles importés : la référence finit par ce code)
const COUL_LD=paires('0:11|1:7|2:6|3:39|4:5|5:47|6:8|7:9|8:10|9:62|10:36|11:40|12:25|13:23|14:3|15:1|17:38|18:33|19:2|20:44|21:46|22:24|23:109|25:4|26:71|27:34|28:69|29:104|30:157|31:154|33:14|34:20|35:108|36:17|37:50|38:18|39:113|40:13|41:74|42:16|43:15|44:114|45:107|46:19|47:12|52:51|54:121|57:98|60:57|61:52|62:64|63:82|64:122|65:3|66:19|67:12|68:96|69:93|70:88|71:86|72:85|73:42|74:37|75:116|76:117|77:56|78:90|79:60|80:67|81:70|82:65|83:244|84:150|85:89|86:91|89:97|92:28|100:26|110:43|112:73|114:100|115:76|117:101|118:41|120:35|125:32|128:225|129:102|132:111|133:151|134:84|135:66|137:78|142:61|148:77|150:119|151:99|178:81|179:95|183:83|184:252|185:254|186:253|189:235|191:110|212:105|216:27|218:227|219:245|226:103|227:226|231:164|232:87|256:11|272:63|273:7|285:221|288:80|294:118|297:115|300:250|302:162|308:120|313:72|320:59|321:153|322:156|323:152|324:5|326:158|329:159|330:155|334:21|335:58|339:163|341:222|350:4|351:94|353:220|360:228|362:223|363:229|364:224|365:230|366:29|368:236|370:240|373:54|375:9|378:48|379:55|383:22|406:63|449:24|450:106|462:31|484:68|490:34|496:86|503:49|504:95|509:160|510:248|511:1|10002:6|10010:36|10026:71|10030:157|10031:154|10035:108|10036:17|10043:15|10070:88|10073:42|10078:90|10226:103|10308:120|10320:59|10321:153|10322:156|10323:152|10378:48|10484:68');
// nom français vers couleur BrickLink. « Violet » et « Brun moyen » désignent deux couleurs : laissés de côté exprès.
const COUL=paires('Noir:11|Bleu:7|Vert:6|Turquoise foncé:39|Rouge:5|Rose foncé:47|Brun:8|Gris clair ancien:9|Gris foncé ancien:10|Bleu clair:62|Vert vif:36|Turquoise clair:40|Saumon:25|Rose:23|Jaune:3|Blanc:1|Vert clair:38|Jaune clair:33|Beige:2|Light Violet:44|Dark Blue Violet:109|Orange:4|Magenta:71|Vert citron:34|Beige foncé:69|Rose vif:104|Lavande moyen:157|Lavande:154|Very Light Orange:96|Bright Reddish Lilac:93|Brun-rouge:88|Gris clair:86|Gris foncé:85|Bleu moyen:42|Vert moyen:37|Rose clair:56|Nougat clair:90|Nougat moyen:150|Medium Lilac:89|Blue Violet:97|Nougat:28|Light Salmon:26|Medium Violet:73|Citron moyen:76|Aqua:41|Citron clair:35|Orange clair:32|Nougat foncé:225|Orange clair vif:110|Bleu clair vif:105|Rouille:27|Reddish Lilac:227|Lilac:245|Jaune clair vif:103|Bleu ciel:87|Bleu foncé:63|Vert foncé:80|Brun foncé:120|Maersk Blue:72|Rouge foncé:59|Azur foncé:153|Azur moyen:156|Aqua clair:152|Vert jaunâtre:158|Vert olive:155|Rouge sable:58|Medium Dark Pink:94|Corail:220|Earth Orange:29|Jaune fluo:236|Violet sable:54|Vert sable:48|Bleu sable:55|Fabuland Brown:106|Orange moyen:31|Orange foncé:68|Fabuland Orange:160|Fabuland Pastel Green:248|Transparent bleu foncé:14|Transparent vert:20|Transparent vert vif:108|Transparent rouge:17|Transparent rose foncé:50|Transparent orange néon:18|Transparent bleu très clair:113|Transparent noir:13|Transparent bleu moyen:74|Transparent vert néon:16|Transparent bleu clair:15|Transparent bright reddish lilac:114|Transparent rose:107|Transparent jaune:19|Transparent:12|Transparent violet:51|Transparent jaune néon:121|Transparent orange:98|Transparent vert clair vif:226|Transparent orange clair vif:164|Transparent vert clair:221|Chromé antique brass:57|Chromé bleu:52|Chromé vert:64|Chromé rose:82|Chromé noir:122|Chromé or:21|Chromé argent:22|Métallisé noir:244|Cuivre:84|Nacré gris clair ancien:66|Métallisé bleu:78|Nacré or clair:61|Nacré gris foncé ancien:77|Nacré gris très clair:119|Mat or foncé:81|Mat argent:95|Nacré blanc:83|Métallisé bright red:252|Métallisé bright blue:254|Métallisé vert foncé:253|Reddish Gold:235|Nacré or:115|Métallisé argent:67|Métallisé vert:70|Métallisé or:65|Métallisé cuivre:250|Blanc laiteux:60|Glow In Dark Opaque:46|Glow In Dark Trans:118|Glow In Dark White:159|Transparent pailleté rose foncé:100|Transparent pailleté clair:101|Transparent pailleté violet:102|Transparent pailleté bleu clair:162|Transparent pailleté vert néon:163|Transparent pailleté orange:222|Transparent opale clair:228|Transparent opale bleu clair:223|Transparent opale noir:229|Transparent opale rose foncé:224|Transparent opale violet:230|Speckle Black Copper:116|Speckle Dark Bluish Grey Silver:117|Speckle Black Silver:111|Speckle Black Gold:151|Caoutchouc jaune:3|Caoutchouc noir:11|Caoutchouc bleu:7|Caoutchouc rouge:5|Caoutchouc orange:4|Caoutchouc gris clair ancien:9|Caoutchouc bleu foncé:63|Caoutchouc violet:24|Caoutchouc vert citron:34|Caoutchouc gris clair:86|Caoutchouc flat silver:95|Caoutchouc blanc:1|Caoutchouc vert:6|Caoutchouc vert vif:36|Caoutchouc magenta:71|Caoutchouc lavande moyen:157|Caoutchouc lavande:154|Caoutchouc brun-rouge:88|Caoutchouc bleu moyen:42|Caoutchouc nougat clair:90|Caoutchouc jaune clair vif:103|Caoutchouc brun foncé:120|Caoutchouc rouge foncé:59|Caoutchouc azur foncé:153|Caoutchouc azur moyen:156|Caoutchouc aqua clair:152|Caoutchouc vert sable:48|Caoutchouc orange foncé:68|Caoutchouc transparent jaune:19|Caoutchouc transparent clair:12|Caoutchouc transparent vert vif:108|Caoutchouc transparent rouge:17|Caoutchouc transparent bleu clair:15|Argent mat:95|Or perle:115');
// dessins LDraw dont le numéro BrickLink est différent (relevé sur des inventaires publics)
const MOULE={'6141':'4073','3070b':'3070','3069b':'3069','3068b':'3068','3062b':'3062','3040b':'3040','93888':'3007','92593':'41740','5654L':'5540','4032a':'4032','2654a':'2654','32064a':'32064'};
// numéro LEGO vers numéro BrickLink, quand le dessin ne suffit pas (pièces imprimées, moules voisins)
const ELEMENT={'6472349':'4742pb002','6052204':'14769pb003','6472350':'14769pb670','6472351':'14769pb669','6484083':'67095pb067','6378120':'89678','6267495':'26604','4211570':'2752'};
// suffixes que BrickLink utilise aussi
const SUFFIXE=new Set('2412b 4081b 4085d 4697b 3747b 3245c 4265c 60470b 60475b 3678b 6628a 6538c 4589b 4599b 4623b 4460b 4865b 3684c 48729b 44301b'.split(' '));
const imprimee=p=>/imprim/i.test(p[1]);
const dessin=(n,r)=>String(n.G3.ref[r]||(n.sans?r.replace(/-[^-]*$/,''):''));
function brickLink(n,p){const r=p[0],d=dessin(n,r),o={id:'',coul:0,avis:''};
 if(ELEMENT[r])o.id=ELEMENT[r];else if(/^\d+[a-z]?$/i.test(d))o.id=MOULE[d]||d;
 o.coul=(n.sans&&COUL_LD.get(r.split('-').pop()))||COUL.get(p[3])||0;
 if(imprimee(p)){if(!ELEMENT[r])o.id='';o.avis='Pièce avec un dessin imprimé.'}else if(!o.id)o.avis='Numéro BrickLink inconnu.';else if(/[a-z]$/i.test(o.id)&&!SUFFIXE.has(o.id))o.avis='Il existe plusieurs versions de cette pièce.';
 if(!o.coul)o.avis=(o.avis+' Couleur à choisir vous-même.').trim();return o}
/* ---- pièces rectangulaires simples : dessin vers [sorte, largeur, longueur] ---- */
const REC={},ajoute=(t,s)=>s.split(' ').forEach(x=>{const[d,w,l]=x.split(/[:x]/);REC[d]=[t,+w,+l]});
ajoute('plaque','3024:1x1 3023:1x2 3023b:1x2 3623:1x3 3710:1x4 78329:1x5 3666:1x6 3460:1x8 4477:1x10 60479:1x12 3022:2x2 3021:2x3 3020:2x4 3795:2x6 3034:2x8 3832:2x10 2445:2x12 11212:3x3 3031:4x4 3032:4x6 3035:4x8 3030:4x10 3029:4x12 3958:6x6 3036:6x8 3033:6x10 3028:6x12 41539:8x8');
ajoute('brique','3005:1x1 3004:1x2 3622:1x3 3010:1x4 3009:1x6 3008:1x8 6111:1x10 6112:1x12 3003:2x2 3002:2x3 3001:2x4 2456:2x6 3007:2x8 93888:2x8 3006:2x10');
ajoute('tuile','3070b:1x1 3070:1x1 3069b:1x2 3069:1x2 63864:1x3 2431:1x4 6636:1x6 4162:1x8 3068b:2x2 3068:2x2 26603:2x3 87079:2x4 69729:2x6 1751:4x4');
const EXISTE=new Set(Object.values(REC).map(x=>x.join()));
/* ---- mémoire de la notice ouverte ---- */
let S=null;const vues=new Set(),fiches=new Set();
const nomCle=(p,id)=>{const s=String(id).toLowerCase().replace(/[^a-z0-9-]+/g,'-');if(s===id&&p.length+s.length<=60)return p+s;let h=5381;for(const c of String(id))h=(h*33^c.codePointAt(0))>>>0;return p+s.slice(0,40)+'-'+h.toString(36)};
const cl=r=>r.replace(/[^\w-]/g,'_');
let prevu=0;const rafraichir=()=>{if(!prevu)prevu=requestAnimationFrame(()=>{prevu=0;[...vues,...fiches].forEach(f=>f())})};
function prendre(n){if(!n||n.type!=='notice')return S=null;if(S?.id===n.id){S.n=n;return S}S?.m.oublier();S?.f.oublier();
 S={id:n.id,n,P:n.pieces,ix:new Map(n.pieces.map(p=>[p[0],p])),m:N3D.memoire(nomCle('stock-',n.id),rafraichir),f:N3D.memoire(nomCle('manque-',n.id),rafraichir),set:null,vu:null};
 return S}
const actuel=()=>prendre(N3D.notice());
const eu=p=>Math.min(p[4],Math.max(0,+S.m.lire(cl(p[0]),0)||0)),dit=p=>!!S.f.lire(cl(p[0]),0)&&eu(p)<p[4],reste=p=>p[4]-eu(p);
const ecrire=(p,v)=>{v=Math.max(0,Math.min(p[4],v));sale=true;if(v!==eu(p))S.m.mettre(cl(p[0]),v||null);if(v===p[4]&&S.f.lire(cl(p[0]),0))S.f.mettre(cl(p[0]),null);rafraichir()};
const signaler=(p,manque)=>{if(manque>0)S.f.mettre(cl(p[0]),1);ecrire(p,p[4]-manque)};
let sale=false;const redire=()=>{if(sale){sale=false;N3D.maj(false)}};
const somme=(L,f)=>L.reduce((a,p)=>a+f(p),0);
/* contenu du set d'origine */
async function leSet(){if(!S||S.set)return S?.set;const s=S,id=s.n.cat?.set,c=id&&N3D.catalogue().find(x=>x.id===id);if(!c)return null;let d;try{d=await N3D.donnees(c)}catch(e){return null}if(!d?.sacs)return null;
 const ici=new Map(),sert=new Set();const par=d.pieces.map((p,i)=>d.sacs.filter(x=>x.p.some(y=>y[0]===i)).map(x=>[x.n,x.p.find(y=>y[0]===i)[1]])),qte=par.map(L=>L.reduce((a,x)=>a+x[1],0)),besoin=qte.map(()=>0);
 for(const p of s.P){const i=d.pieces.findIndex(q=>q[0]===(d.alias?.[p[0]]||p[0]));if(i<0)continue;ici.set(p[0],i);besoin[i]+=p[4];sert.add(i)}
 return s.set={id,d,par,ici,trop:qte.map((q,i)=>q-besoin[i]),sacs:d.sacs.map(x=>x.n)}}
const nomSac=n=>n?'Sachet '+n:'À part',listeSacs=L=>{const N=L.filter(x=>x[0]).map(x=>x[0]);return N.length?(N.length>1?'sachets ':'sachet ')+N.join(', ').replace(/, (\d+)$/,' et $1'):'à part dans la boîte'};
/* ---- style ---- */
document.head.append(el('style','',`
.pieces-haut{position:sticky;top:-16px;z-index:3;background:var(--bg);margin:-16px -20px 0;padding:14px 20px 10px;border-bottom:1px solid var(--line)}
.pieces-ong{display:flex;gap:8px;margin-bottom:12px}.pieces-ong button{flex:1 1 auto;padding:8px 4px;line-height:1.2}
.pieces-ong [aria-pressed=true],.pieces-puces [aria-pressed=true]{background:var(--ink);color:var(--bg);border-color:var(--ink)}
.pieces-tx{font-weight:600;font-variant-numeric:tabular-nums}.pieces-j{height:12px;border-radius:6px;background:var(--line);overflow:hidden;margin:5px 0 0}.pieces-j i{display:block;height:100%;background:var(--red);transition:width .3s}.pieces-j.ok i{background:var(--ok)}
.pieces-fil{display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-top:12px}.pieces-fil input[type=search]{flex:2 1 200px;width:auto}.pieces-fil select{flex:1 1 150px;min-height:44px;font:inherit;color:inherit;background:var(--bg);border:1px solid var(--line);border-radius:8px;padding:8px}
.pieces-fil .reg{flex:0 0 auto;border:0;padding:4px 0;font-weight:600}
.pieces-puces{display:flex;gap:8px;overflow-x:auto;padding:3px 3px 8px;margin:10px -3px 0;scrollbar-width:thin}.pieces-puces button{flex:none;min-width:48px}.pieces-puces.pli{flex-wrap:wrap}
.pieces-l h3{font:700 17px/1.2 "Red Hat Display",system-ui,sans-serif;margin:22px 0 10px;display:flex;align-items:center;gap:8px}.pieces-l h3 i{width:16px;height:16px;border-radius:50%;border:1px solid var(--mut);flex:none}.pieces-l h3 small{color:var(--mut);font:400 14px "Red Hat Text",system-ui,sans-serif}
.pieces-g{display:grid;grid-template-columns:repeat(auto-fill,minmax(318px,1fr));gap:10px;align-items:start}
.pieces-c{display:grid;grid-template-columns:72px minmax(0,1fr);gap:4px 12px;align-items:center;border:1px solid var(--line);border-radius:10px;padding:8px;content-visibility:auto;contain-intrinsic-size:auto 118px}
.pieces-c.ok{border-color:var(--ok);background:color-mix(in srgb,var(--ok) 9%,var(--bg))}
.pieces-v{padding:0;border:0;background:none;width:72px;height:72px;min-height:0;display:block}.pieces-v .i{display:block;width:72px;height:72px;border-radius:8px}
.pieces-c b{font-weight:600;line-height:1.25;display:block}.pieces-c small{color:var(--mut);display:block;line-height:1.35}
.pieces-pm{display:flex;flex-wrap:wrap;align-items:center;gap:4px;margin-top:6px;font-variant-numeric:tabular-nums}.pieces-pm button{min-width:44px;padding:0 10px}.pieces-pm .r{width:44px;padding:0;font-size:22px;line-height:1}.pieces-pm span{min-width:66px;text-align:center;font-weight:600}
.pieces-c.ok .pieces-pm span{color:var(--ok)}
.pieces-bas{display:flex;flex-wrap:wrap;gap:8px;margin-top:26px}
.pieces-info{display:flex;flex-wrap:wrap;gap:8px 14px;align-items:center;border:1px solid var(--line);border-radius:10px;padding:10px 14px;margin-top:14px}.pieces-info p{margin:0;flex:1 1 220px}
.pieces-id{grid-column:1/-1;border-top:1px solid var(--line);margin-top:4px;padding-top:8px}.pieces-id ul{margin:0;padding:0;list-style:none;display:grid;gap:8px}.pieces-id li{line-height:1.4}.pieces-id li b{display:block}.pieces-id p{margin:0;color:var(--mut)}
.pieces-mq{color:light-dark(#a3161a,#ff9c94);font-weight:600}.pieces-c small.pieces-mq{color:light-dark(#a3161a,#ff9c94);font-size:15px}
.pieces-ach{max-width:720px}.pieces-ach ol{margin:12px 0;padding-left:24px;display:grid;gap:6px}.pieces-ach p{margin:12px 0}.pieces-ach textarea{width:100%;height:200px;font:14px/1.4 ui-monospace,Consolas,monospace;color:inherit;background:var(--bg);border:1px solid var(--line);border-radius:8px;padding:10px;resize:vertical;white-space:pre;overflow:auto}
.pieces-ach .act{margin:10px 0}.pieces-ach .rg{min-width:190px}.pieces-ach ul{margin:6px 0 0;padding-left:22px;display:grid;gap:4px}
.pieces-ach .pieces-dit{margin:0 0 8px;min-height:1.4em;font-weight:600;color:var(--ok)}
.pieces-fi{margin-top:16px;border-top:1px solid var(--line);padding-top:14px;display:grid;gap:10px;justify-items:start}.pieces-fi .pieces-pm{margin:0}.pieces-fi .pieces-pm span{min-width:110px}.pieces-fi .pieces-id{border:0;padding:0;margin:0}
.pieces-q{margin:0 0 16px}
@media(max-width:820px){.pieces-fil input[type=search]{flex:1 1 100%}.pieces-fil select{flex:1 1 130px}.pieces-fil .reg,.pieces-fil>button{flex:1 1 auto}.pieces-haut{margin:-16px -20px 0;padding:10px 12px}dialog.plein#pieces-f>.dc{padding-left:12px;padding-right:12px}.pieces-haut{margin-left:-12px;margin-right:-12px}.pieces-ong{margin-bottom:10px;gap:6px}.pieces-ong button{font-size:15px}.pieces-g{grid-template-columns:minmax(0,1fr)}.pieces-bas button{flex:1 1 100%}.pieces-ach .act button{flex:1 1 100%}}
`));
/* ---- question avant un geste définitif ---- */
let DQ=null;function demander(titre,texte,oui,f){if(!DQ){const d=el('dialog'),h=el('h2'),p=el('p','pieces-q'),m=el('div','act'),a=el('button','','Annuler'),b=el('button','rg');h.id='pieces-qt';d.setAttribute('aria-labelledby',h.id);h.style.marginBottom='10px';a.onclick=()=>d.close();d.onclick=e=>{if(e.target===d)d.close()};m.append(a,b);d.append(h,p,m);document.body.append(d);DQ={d,h,p,b}}
 DQ.h.textContent=titre;DQ.p.textContent=texte;DQ.b.textContent=oui;DQ.b.onclick=()=>{DQ.d.close();f()};DQ.d.showModal()}
/* ---- calculs 3D : pièces cachées et découpes sûres ---- */
const pause=()=>new Promise(r=>setTimeout(r));
const CACHE=new Map();
function cachees(){const n=N3D.notice();if(!n?.pret3d||n.type!=='notice')return Promise.resolve(null);if(!CACHE.has(n.id))CACHE.set(n.id,calculer(n).catch(()=>{CACHE.delete(n.id);return null}));return CACHE.get(n.id)}
// Dessine le modèle fini hors écran, une teinte par pièce, sous 160 angles. Une pièce qui n'a jamais un seul point visible est cachée.
async function calculer(n){const T=N3D.trois,FIN=T.final(),L=FIN.map((x,i)=>({x,i})).filter(({x})=>!/transparent|laiteux/i.test(S.ix.get(x.ref)?.[3]||''));let nv=0,ni=0;for(const{x}of L){const g=T.geo(x.ref);nv+=g.P.length;ni+=g.I.length}
 const A=new Float32Array(nv),C=new Uint8Array(nv),I=new Uint32Array(ni);let v=0,q=0,k=0;const bb=new THREE.Box3(),pt=new THREE.Vector3();
 for(const{x,i}of L){const g=T.geo(x.ref),e=x.m.elements,b=v/3,id=i+1;for(let j=0;j<g.P.length;j+=3){const a=g.P[j],y=g.P[j+1],z=g.P[j+2];for(let c=0;c<3;c++)A[v+j+c]=e[c]*a+e[c+4]*y+e[c+8]*z+e[c+12];C[v+j]=id&255;C[v+j+1]=id>>8&255;C[v+j+2]=id>>16;bb.expandByPoint(pt.set(A[v+j],A[v+j+1],A[v+j+2]))}
  for(let j=0;j<g.I.length;j++)I[q+j]=g.I[j]+b;v+=g.P.length;q+=g.I.length;if(++k%150===0)await pause();if(N3D.notice()?.id!==n.id)throw 0}
 const f=new THREE.BufferGeometry().setAttribute('position',new THREE.BufferAttribute(A,3)).setAttribute('color',new THREE.BufferAttribute(C,3,true)).setIndex(new THREE.BufferAttribute(I,1));
 const mat=new THREE.ShaderMaterial({side:THREE.DoubleSide,vertexShader:'attribute vec3 color;varying vec3 c;void main(){c=color;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}',fragmentShader:'varying vec3 c;void main(){gl_FragColor=vec4(c,1.);}'});
 const me=new THREE.Mesh(f,mat);me.frustumCulled=false;const sc=new THREE.Scene();sc.add(me);const W=1024,sp=bb.getBoundingSphere(new THREE.Sphere()),R=sp.radius,cam=new THREE.OrthographicCamera(-R,R,R,-R,.1,R*4+1);
 const r=new THREE.WebGLRenderer({antialias:false}),cible=new THREE.WebGLRenderTarget(W,W,{minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter,generateMipmaps:false}),B=new Uint8Array(W*W*4),M=new Uint32Array(B.buffer),vu=new Uint8Array(FIN.length+1);
 try{if(r.getContext().isContextLost())throw 0;r.setClearColor(0,1);r.setRenderTarget(cible);const V=160,fin=performance.now()+45e3;for(let i=0;i<V;i++){if(performance.now()>fin)throw 0; // machine trop lente : dans le doute, on ne dit rien
  const y=1-2*(i+.5)/V,a=i*2.39996,h=Math.sqrt(1-y*y);cam.up.set(0,Math.abs(y)>.95?0:1,Math.abs(y)>.95?1:0);cam.position.set(Math.cos(a)*h,y,Math.sin(a)*h).multiplyScalar(R*2).add(sp.center);cam.lookAt(sp.center);r.clear();r.render(sc,cam);r.readRenderTargetPixels(cible,0,0,W,W,B);let av=-1;for(let j=0;j<M.length;j++){const p=M[j];if(p!==av){av=p;const id=p&0xffffff;if(id<=FIN.length)vu[id]=1}}await pause()}}
 finally{f.dispose();mat.dispose();cible.dispose();r.dispose();r.forceContextLoss()}
 if(L.filter(({i})=>vu[i+1]).length<Math.min(3,L.length))throw 0; // rendu vide : on ne conclut rien
 const o=new Map();for(const{x,i}of L){let e=o.get(x.ref);if(!e)o.set(x.ref,e={cache:0,vues:0,et:new Map()});vu[i+1]?e.vues++:e.cache++;const s=e.et.get(x.n)||[0,0];s[vu[i+1]?1:0]++;e.et.set(x.n,s)}return o}
// Boîte d'une pièce rectangulaire vue depuis une autre pièce, sinon null
const boiteRec=(ref,M)=>{const t=REC[dessin(S.n,ref)];if(!t)return null;const g=N3D.trois.geo(ref).b,e=M.elements;for(const i of[0,1,2,4,5,6,8,9,10])if(Math.min(Math.abs(e[i]),Math.abs(Math.abs(e[i])-1))>.02)return null;if(e[5]<.98)return null;return{t:t[0],b:g.clone().applyMatrix4(M)}};
// Étapes où l'on peut couper la pièce en deux : partout, une pièce simple déjà posée tient les deux moitiés ensemble.
const DEC=new Map();
function decoupes(ref){const n=N3D.notice(),t=REC[dessin(S.n,ref)];if(!t||!n?.pret3d||imprimee(S.ix.get(ref)))return null;const k=S.id+'|'+ref;if(DEC.has(k))return DEC.get(k);
 const T=N3D.trois,FIN=T.final(),[sorte,w,l]=t,g=T.geo(ref).b,hx=g.max.x-g.min.x,hz=g.max.z-g.min.z,H=sorte==='brique'?1.2:.4,pr=(a,b)=>Math.abs(a-b)<.03;let r=null;
 if(pr(g.min.y,-H)&&pr(Math.max(hx,hz),l)&&pr(Math.min(hx,hz),w)&&l>1){const O=[],voir=(a,b,larg,axe)=>{const f=(x,y)=>[sorte,...[x,y].sort((c,d)=>c-d)].join();if(EXISTE.has(f(larg,a))&&EXISTE.has(f(larg,b)))O.push({a,b,larg,axe,et:[]})},long=hx>=hz?'x':'z';
  for(let a=l>>1;a>=1;a--){voir(a,l-a,w,long);if(w===l)voir(a,l-a,w,long==='x'?'z':'x')}
  const X=FIN.filter(x=>x.ref===ref),sc=k=>S.n.G3.et[k-1].s,oui=O.map(()=>new Map());
  for(const x of X){const inv=x.m.clone().invert(),V=[];for(const y of FIN){if(y===x||y.n>x.n||sc(y.n)!==sc(x.n))continue;const p=new THREE.Vector3().setFromMatrixPosition(y.m).applyMatrix4(inv);if(Math.abs(p.x)>14||Math.abs(p.z)>14||Math.abs(p.y)>2)continue;const q=boiteRec(y.ref,inv.clone().multiply(y.m));if(!q)continue;
    const dessus=sorte!=='tuile'&&pr(q.b.min.y,0),dessous=q.t!=='tuile'&&pr(q.b.max.y-.2,-H);if(dessus||dessous)V.push(q.b)}
   O.forEach((o,i)=>{const u=o.axe,z=u==='x'?'z':'x',coupe=[g.min[u]+o.a,g.min[u]+o.b],tient=coupe.some(c=>V.some(b=>Math.min(b.max[z],g.max[z])-Math.max(b.min[z],g.min[z])>.9&&c-Math.max(b.min[u],g.min[u])>.9&&Math.min(b.max[u],g.max[u])-c>.9));const m=oui[i];m.set(x.n,(m.get(x.n)??true)&&tient)})}
  const F=O.map((o,i)=>({...o,et:[...oui[i]].filter(x=>x[1]).map(x=>x[0]).sort((a,b)=>a-b)})).filter(o=>o.et.length).sort((a,b)=>b.et.length-a.et.length||Math.abs(a.a-a.b)-Math.abs(b.a-b.b));r=F[0]||null}
 const o={sorte,w,l,H,deux:r};DEC.set(k,o);return o}
const etapes=L=>(L.length>1?'aux étapes ':'à l\'étape ')+(L.length>6?L.slice(0,6).join(', ')+' et '+(L.length-6>1?L.length-6+' autres':'une autre'):L.join(', ').replace(/, (\d+)$/,' et $1')),dim=(a,b)=>Math.min(a,b)+'×'+Math.max(a,b);
// 4540203 : appelée « Plaque ronde 2×2 » dans le set, mais c'est le dessus d'un plateau tournant (3679)
const PIEGE=new Set(['4540203']);
const COUDE=/technic|pin|axe|connecteur|pneu/i;
/* propositions pour une pièce : [titre, explication] ; seulement ce qui est sûr */
async function idees(ref){const p=S.ix.get(ref),n0=S,o=[],simple=!COUDE.test(p[1]);
 const s=await leSet();if(s){const i=s.ici.get(ref);if(i!==undefined&&s.trop[i]>0)o.push(['Cherchez encore dans votre boîte','Le set '+s.id+' contient '+(s.trop[i]>1?s.trop[i]+' pièces pareilles':'une pièce pareille')+' en plus de celles du modèle ('+listeSacs(s.par[i])+').']);
  if(simple&&!imprimee(p)){const A=s.d.pieces.map((q,j)=>[q,j]).filter(([q,j])=>j!==i&&s.trop[j]>0&&!PIEGE.has(q[0])&&q[1]===p[1]&&q[2]===p[2]&&!imprimee(q));if(A.length)o.push(['Une autre couleur, déjà dans votre boîte','Le set '+s.id+' en contient en '+A.map(([q,j])=>q[3].toLowerCase()+' ('+s.trop[j]+', '+listeSacs(s.par[j])+')').join(' et en ')+', dont le modèle n\'a pas besoin.'])}}
 if(S!==n0)return[];const d=decoupes(ref);
 if(simple&&!imprimee(p))o.push(['La même pièce, autre couleur','Elle tient aussi bien. La différence se verra un peu.','coul']);
 if(imprimee(p))o.push(['La même pièce sans dessin','Elle tient aussi bien. Il manquera juste le dessin.']);
 if(d){const N=d.sorte;if(N==='brique')o.push(['Trois plaques '+dim(d.w,d.l)+' empilées','Trois plaques font la même hauteur qu\'une brique. Serrez-les bien : c\'est un peu moins solide.']);
  if(d.deux){const x=d.deux,A=x.a===x.b?'Deux '+N+'s '+dim(x.larg,x.a):'Une '+N+' '+dim(x.larg,x.a)+' et une '+N+' '+dim(x.larg,x.b);o.push([A+' côte à côte','Possible '+etapes(x.et)+(tousLa(ref,x.et)?'':' seulement')+'. C\'est un peu moins solide : appuyez bien.'])}}
 return o}
/* étapes où toutes les pièces de cette référence sont cachées dans le modèle fini */
async function ideeCachee(ref){const p=S.ix.get(ref),h=(await cachees())?.get(ref);if(!h?.cache)return null;const E=[...h.et].filter(x=>x[1][0]&&!x[1][1]).map(x=>x[0]).sort((a,b)=>a-b);if(!E.length)return null;const t=etapes(E),k=E.reduce((a,n)=>a+h.et.get(n)[0],0);
 return{tout:!h.vues,L:['N\'importe quelle couleur',t[0].toUpperCase()+t.slice(1)+', '+(k>1?'ces pièces sont cachées':'cette pièce est cachée')+' à la fin. Prenez la même pièce dans la couleur que vous voulez.']}}
const tousLa=(ref,E)=>S.n.etapes.filter(e=>e[2].some(x=>x[0]===ref)).every(e=>E.includes(e[0]));
function blocIdees(ref){const b=el('div','pieces-id'),p=S.ix.get(ref),chez=S.id,ligne=([a,t,k])=>{const l=app(el('li'),el('b','',a),t);if(k)l.dataset.k=k;return l},visible=()=>b.scrollIntoView({block:'nearest'});b.setAttribute('role','status');b.append(el('p','','Je cherche des idées…'));
 setTimeout(async()=>{let L=[],c=null;try{L=await idees(ref)}catch(e){}const u=el('ul'),att=el('p','','Je regarde si elle est cachée dans le modèle fini…');u.append(...L.map(ligne));const calcul=!COUDE.test(p[1])&&N3D.notice()?.pret3d;b.replaceChildren(u,...(calcul?[att]:[]));if(b.isConnected)visible();
  if(calcul){await pause();try{c=await ideeCachee(ref)}catch(e){}att.remove();if(S?.id!==chez)return;if(c){if(c.tout)u.querySelector('[data-k=coul]')?.remove();u.prepend(ligne(c.L));L.push(c.L)}}
  if(!L.length)b.replaceChildren(el('p','','Pas d\'idée sûre pour cette pièce. Le mieux est de la racheter.'));if(b.isConnected)visible()},30);return b}
/* ---- cartes ---- */
const nomEntier=p=>p[1]+' '+p[2]+' '+p[3].toLowerCase();
function image(p){const b=el('button','pieces-v');b.setAttribute('aria-label','Voir : '+nomEntier(p));b.append(N3D.vignette(p[0]));b.onclick=()=>N3D.fiche(p[0]);return b}
const texte=p=>app(el('div'),el('b','',p[1]),el('small','',p[2]+', '+p[3].toLowerCase()));
function bouton(t,f,c='',a){const b=el('button',c,t);if(a)b.setAttribute('aria-label',a);b.onclick=f;return b}
/* ---- fenêtre ---- */
let F=null,vue='',cache=0,tri='couleur',sacCh='',choix='bl',filtreM='tout',quoiQ='',quoiC='',maVue=0,focusApres=null;
const VUES=[['prep','Préparer'],['manque','Manquantes'],['achat','Acheter']];
function ouvrir(v){if(!actuel())return;F??=N3D.fenetre({id:'pieces-f',titre:'Préparer les pièces',fermer:()=>{maVue++;vues.clear();redire()}});quoiQ=quoiC=sacCh='';montrer(v);F.ouvrir();F.corps.scrollTop=0}
function onglets(v){const d=el('div','pieces-ong');d.setAttribute('role','group');d.setAttribute('aria-label','Que voulez-vous voir ?');VUES.forEach(([k,t])=>{const b=bouton(t,()=>{if(k===vue)return;montrer(k);F.corps.scrollTop=0;F.corps.querySelector('.pieces-ong [aria-pressed=true]')?.focus()});b.setAttribute('aria-pressed',k===v);d.append(b)});return d}
function montrer(v){vue=v;maVue++;vues.clear();F.titre({prep:'Préparer les pièces',manque:'Pièces manquantes',achat:'Liste d\'achat'}[v]);F.corps.replaceChildren();({prep:vuePrep,manque:vueManque,achat:vueAchat})[v]()}
/* groupes */
const FORMES=[['Briques',/^brique/i],['Plaques',/^plaque/i],['Tuiles (lisses)',/^tuile/i],['Pentes',/^pente|^arche/i],['Équerres',/^équerre/i],['Ailes',/^aile/i],['Technic',/^technic/i]];
const forme=p=>/^technic/i.test(p[1])?'Technic':(FORMES.find(f=>f[1].test(p[1]))||['Autres pièces'])[0];
const surface=p=>(p[2].match(/\d+/g)||[1]).slice(0,2).reduce((a,x)=>a*x,1);
function grouper(L){if(tri==='forme')return[...FORMES.map(f=>f[0]),'Autres pièces'].map(k=>[k,L.filter(p=>forme(p)===k).sort((a,b)=>a[1].localeCompare(b[1],'fr')||surface(a)-surface(b))]).filter(g=>g[1].length);
 if(tri==='sac'&&S.set)return[...S.set.sacs.filter(n=>n),...S.set.sacs.filter(n=>!n)].filter(n=>sacCh===''||n===sacCh).map(n=>[nomSac(n),L.filter(p=>S.set.par[S.set.ici.get(p[0])]?.some(x=>x[0]===n)),n]).concat(sacCh===''?[['Pas dans le set',L.filter(p=>!S.set.ici.has(p[0]))]]:[]).filter(g=>g[1].length);
 const K=[...new Set(S.P.map(p=>p[3]))];return K.map(k=>[k,L.filter(p=>p[3]===k)]).filter(g=>g[1].length)}
const simple=x=>x.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g,'').replace(/×/g,'x').replace(/(\d)\s*x\s*(?=\d)/g,'$1x');
function trouve(p,mots){const t=simple(p.join(' ')+' '+dessin(S.n,p[0])),T=t.split(/[^a-z0-9⅔⅓½]+/);return mots.every(m=>/^\d+(x\d+)+$/.test(m)?[m,m.split('x').reverse().join('x')].some(k=>T.some(y=>y===k||y.startsWith(k+'x'))):t.includes(m)||(/s$/.test(m)&&t.includes(m.slice(0,-1))))}
function listeCartes(zone,vide,carte,garder){ // cartes groupées ; filtrer ne fait que cacher, sans tout redessiner
 let G=[];const remplir=()=>{G=grouper(S.P.filter(garder)).map(([t,L,n])=>{const h=el('h3'),q=el('small'),g=el('div','pieces-g');if(tri==='couleur'){const i=el('i');i.style.background='#'+(S.n.G3.hex[t]||'888');h.append(i)}h.append(t,q);const C=L.map(p=>carte(p,n));g.append(...C.map(c=>c.e));return{h,g,C,q,n}});zone.replaceChildren(...G.flatMap(x=>[x.h,x.g]),vide);filtrer()},
 filtrer=()=>{const mots=simple(quoiQ).split(/\s+/).filter(Boolean);let tot=0;G.forEach(x=>{let k=0;x.C.forEach(c=>{c.maj();const v=(!quoiC||c.p[3]===quoiC)&&trouve(c.p,mots)&&!c.masque();c.e.hidden=!v;if(v)k++});x.h.hidden=x.g.hidden=!k;x.q.textContent=pl(k,'sorte');tot+=k});vide.hidden=tot>0;return tot};
 return{remplir,filtrer,cartes:()=>G.flatMap(x=>x.C)}}
/* passer au bouton suivant quand la carte du bouton disparaît */
function suivant(carte){const L=[...F.corps.querySelectorAll('.pieces-c')],i=L.indexOf(carte),d=carte.contains(document.activeElement);return()=>{if(!d||!carte.hidden&&carte.isConnected)return;const x=L.slice(i+1).concat(L.slice(0,i).reverse()).find(c=>!c.hidden&&c.isConnected);x?.querySelector('.pieces-pm button:not(:disabled)')?.focus({preventScroll:true})}}
/* ---- vue : préparer ---- */
function vuePrep(){const moi=maVue,haut=el('div','pieces-haut'),tx=el('div','pieces-tx'),j=el('div','pieces-j'),i=el('i'),fil=el('div','pieces-fil'),q=el('input'),co=el('select'),tr=el('select'),puces=el('div','pieces-puces'),lab=el('label','reg'),chk=el('input'),pose=el('div','pieces-info'),zone=el('div','pieces-l'),vide=el('p','vide'),bas=el('div','pieces-bas');
 tx.setAttribute('aria-live','polite');j.append(i);q.type='search';q.placeholder='Chercher : plaque 1x2';q.value=quoiQ;q.setAttribute('aria-label','Chercher une pièce');co.setAttribute('aria-label','Choisir une couleur');tr.setAttribute('aria-label','Ranger la liste');
 co.append(new Option('Couleur : toutes',''),...[...new Set(S.P.map(p=>p[3]))].map(x=>new Option(x,x)));co.value=quoiC;
 tr.append(new Option('Par couleur','couleur'),new Option('Par forme','forme'));if(tri==='sac'&&!S.n.cat?.set)tri='couleur';tr.value=tri==='sac'?'couleur':tri;
 chk.type='checkbox';chk.checked=!!cache;lab.append(el('span','','Cacher ce que j\'ai'),chk);fil.append(q,co,tr,lab);puces.hidden=true;puces.setAttribute('role','group');puces.setAttribute('aria-label','Choisir un sachet');
 const partis=new Set();if(cache)S.P.forEach(p=>eu(p)===p[4]&&partis.add(p[0]));
 const carte=(p,n)=>{const e=el('div','pieces-c'),pm=el('div','pieces-pm'),nb=el('span'),nom=nomEntier(p),ici=tri==='sac'?S.set?.par[S.set.ici.get(p[0])]:null,q0=ici?.find(x=>x[0]===n)?.[1],plusieurs=ici?.length>1;
   const aller=v=>{ecrire(p,v);maj();if(cache&&eu(p)===p[4]){const s=suivant(e);setTimeout(()=>{if(moi===maVue&&cache&&eu(p)===p[4]){partis.add(p[0]);if(e.contains(document.activeElement)||document.activeElement===document.body){listeP.filtrer();s()}else listeP.filtrer()}},700)}else partis.delete(p[0])};
   const a=bouton('−',()=>aller(eu(p)-1),'r','Enlever une pièce : '+nom),z=bouton('+',()=>aller(eu(p)+1),'r','Ajouter une pièce : '+nom),t=bouton(plusieurs?'+ '+Math.min(q0,p[4]):'Tout',()=>aller(plusieurs?eu(p)+q0:p[4]),'',(plusieurs?'J\'ai les '+q0+' de ce sachet : ':'J\'ai tout : ')+nom),d=texte(p);
   if(plusieurs)d.append(el('small','','Ici : '+q0+'. Aussi : '+listeSacs(ici.filter(x=>x[0]!==n))));const maj=()=>{const v=eu(p),ok=v===p[4];nb.textContent=v+' sur '+p[4];e.classList.toggle('ok',ok);a.disabled=!v;z.disabled=t.disabled=ok};
   pm.append(a,nb,z);if(p[4]>1)pm.append(t);d.append(pm);e.append(image(p),d);maj();return{e,p,maj,masque:()=>cache&&partis.has(p[0])}};
 const listeP=listeCartes(zone,vide,carte,()=>true),tete=()=>{const v=somme(S.P,eu),t=somme(S.P,p=>p[4]),fini=v===t;tx.textContent=fini?'Bravo, vous avez les '+t+' pièces !':pl(v,'pièce')+' sur '+t+(v>1?' trouvées':' trouvée');i.style.width=v/t*100+'%';j.classList.toggle('ok',fini);tout.disabled=fini;zero.disabled=!v&&!S.P.some(dit);
   vide.textContent=cache&&fini?'Tout est là. Vous pouvez commencer à construire !':cache&&!quoiQ&&!quoiC?'Rien à chercher ici : vous avez tout.':'Aucune pièce ne correspond. Essayez un autre mot ou une autre couleur.';
   const f=new Set(N3D.etat().faites),Q=new Map();S.n.etapes.forEach(([k,,L])=>f.has(k)&&L.forEach(([r,x])=>Q.set(r,(Q.get(r)||0)+x)));const plus=[...Q].filter(([r,x])=>S.ix.has(r)&&eu(S.ix.get(r))<x),nq=[...Q.values()].reduce((a,x)=>a+x,0);pose.hidden=!plus.length;if(plus.length)pose.replaceChildren(el('p','','Vous avez déjà posé '+pl(nq,'pièce')+' sur le modèle.'),bouton(nq>1?'Les compter':'La compter',()=>{plus.forEach(([r,x])=>ecrire(S.ix.get(r),Math.min(x,S.ix.get(r)[4])));pose.hidden=true}))};
 const tout=bouton('J\'ai toutes les pièces',()=>demander('Vous avez toutes les pièces ?','Les '+pl(S.n.total,'pièce')+' seront cochées d\'un coup.','Oui, tout cocher',()=>S.P.forEach(p=>{ecrire(p,p[4]);if(cache)partis.add(p[0])}))),
  zero=bouton('Remettre à zéro',()=>demander('Tout remettre à zéro ?','Toutes les pièces seront décochées. Ce choix est définitif.','Oui, tout effacer',()=>{partis.clear();S.m.vider();S.f.vider();rafraichir()}));
 let tb=0;q.oninput=()=>{clearTimeout(tb);tb=setTimeout(()=>{if(moi===maVue){quoiQ=q.value;tete();listeP.filtrer()}},150)};co.onchange=()=>{quoiC=co.value;tete();listeP.filtrer()};chk.onchange=()=>{cache=chk.checked?1:0;partis.clear();if(cache)S.P.forEach(p=>eu(p)===p[4]&&partis.add(p[0]));tete();listeP.filtrer()};
 const sacs=()=>{const ok=tri==='sac'&&S.set;puces.hidden=!ok;if(!ok)return;const L=['',...S.set.sacs.filter(n=>n),...S.set.sacs.filter(n=>!n)];puces.replaceChildren(...L.map(n=>{const b=bouton(n===''?'Tous les sachets':n?String(n):'À part',()=>{sacCh=n;[...puces.children].forEach(x=>x.setAttribute('aria-pressed',x===b));listeP.remplir()},'',n===''?'':nomSac(n));b.setAttribute('aria-pressed',n===sacCh);return b}))};
 tr.onchange=()=>{tri=tr.value;sacCh='';sacs();listeP.remplir()};
 haut.append(onglets('prep'),tx,j);fil.append(tout);bas.append(zero);F.corps.append(haut,fil,puces,pose,zone,bas);tete();sacs();listeP.remplir();
 vues.add(()=>{tete();listeP.cartes().forEach(c=>{c.maj();if(eu(c.p)<c.p[4])partis.delete(c.p[0])});if(cache)listeP.filtrer()});
 leSet().then(s=>{if(!s||moi!==maVue)return;tr.append(new Option('Par sachet d\'origine','sac'));if(tri==='sac'){tr.value='sac';sacs();listeP.remplir()}})}
/* ---- vue : manquantes ---- */
const manque=()=>{const T=S.P.filter(reste),D=T.filter(dit);return{T,D}};
const defautM=()=>{const{T,D}=manque();return D.length&&D.length<T.length&&S.P.filter(p=>eu(p)&&!dit(p)).length<S.P.length/2?'dit':'tout'};
let touche=false;
function vueManque(){const moi=maVue,haut=el('div','pieces-haut'),tx=el('div','pieces-tx'),puces=el('div','pieces-puces pli'),info=el('p','vide'),zone=el('div','pieces-l'),vide=el('p','vide'),bas=el('div','pieces-bas');tx.setAttribute('aria-live','polite');info.style.marginTop='14px';
 if(!touche)filtreM=defautM();if(tri==='sac')tri='couleur';const qq=[quoiQ,quoiC];quoiQ=quoiC='';
 const garder=p=>reste(p)>0&&(filtreM==='tout'||dit(p));
 const carte=p=>{const e=el('div','pieces-c'),d=texte(p),k=el('small','pieces-mq'),pm=el('div','pieces-pm');let ideeB=null,attente=false;
  const f1=bouton('J\'en ai trouvé une',()=>{const s=suivant(e);attente=reste(p)===1;ecrire(p,eu(p)+1);maj();apres(s)},'','J\'en ai trouvé une : '+nomEntier(p)),id=bouton('Idées',()=>{const o=!ideeB;if(o){ideeB=blocIdees(p[0]);e.append(ideeB)}else{ideeB.remove();ideeB=null}id.setAttribute('aria-expanded',o)},'','Idées pour remplacer : '+nomEntier(p));id.setAttribute('aria-expanded','false');
  const apres=s=>{if(!reste(p)){attente=true;setTimeout(()=>{attente=false;if(moi===maVue){l.filtrer();s()}},700)}},maj=()=>{const r=reste(p);k.textContent=r?'Il en manque '+r+(p[4]>1?' sur '+p[4]:''):'Trouvée !';k.classList.toggle('pieces-mq',!!r);e.classList.toggle('ok',!r);f1.textContent=p[4]>1&&r>1?'J\'en ai trouvé une':'Je l\'ai trouvée';f1.disabled=!r};
  d.append(k,pm);pm.append(f1,id);e.append(image(p),d);maj();return{e,p,maj,masque:()=>!garder(p)&&!attente}};
 const l=listeCartes(zone,vide,carte,garder),tete=()=>{const{T,D}=manque(),L=filtreM==='dit'?D:T,k=somme(L,reste);tx.textContent=k?'Il manque '+pl(k,'pièce')+(L.length>1?' ('+L.length+' sortes)':''):'Il ne manque rien. Tout est prêt !';
  puces.hidden=!D.length||(D.length===T.length&&filtreM==='tout');puces.replaceChildren(...[['tout','Tout ce qui reste ('+somme(T,reste)+')'],['dit','Signalées ('+somme(D,reste)+')']].map(([v,t])=>{const b=bouton(t,()=>{touche=true;filtreM=v;tete();l.remplir()});b.setAttribute('aria-pressed',filtreM===v);return b}));
  info.hidden=!k||somme(S.P,eu)>0;info.textContent='Vous n\'avez encore rien coché. Toutes les pièces du modèle sont donc dans cette liste. Commencez par « Préparer ».';vide.textContent=filtreM==='dit'&&T.length?'Aucune pièce signalée.':'Il ne manque rien. Bonne construction !';achat.hidden=!k};
 const achat=bouton('Faire ma liste d\'achat',()=>{montrer('achat');F.corps.scrollTop=0;F.corps.querySelector('.pieces-ong [aria-pressed=true]')?.focus()},'rg');bas.style.marginTop='14px';bas.append(achat);
 haut.append(onglets('manque'),tx,puces);F.corps.append(haut,info,bas,zone);tete();l.remplir();vues.add(()=>{tete();const C=l.cartes();C.forEach(c=>c.maj());const ici=new Set(C.map(c=>c.p[0]));S.P.some(p=>garder(p)&&!ici.has(p[0]))?l.remplir():l.filtrer()})}
/* ---- vue : acheter ---- */
const xml=x=>String(x).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&apos;'}[c]));
function exporter(L){const M=new Map(),hors=[],voir=[];for(const p of L){const b=brickLink(S.n,p),q=reste(p);if(b.avis)(b.id?voir:hors).push([p,b]);if(!b.id)continue;const k=b.id+'|'+b.coul,o=M.get(k);o?o.q+=q:M.set(k,{id:b.id,c:b.coul,q})}
 const E=L.filter(p=>!S.n.sans&&/^\d{6,7}$/.test(p[0]));
 return{xml:'<INVENTORY>\n'+[...M.values()].map(o=>'<ITEM><ITEMTYPE>P</ITEMTYPE><ITEMID>'+xml(o.id)+'</ITEMID>'+(o.c?'<COLOR>'+o.c+'</COLOR>':'')+'<MINQTY>'+o.q+'</MINQTY></ITEM>').join('\n')+'\n</INVENTORY>',nx:M.size,hors,voir,
  csv:'elementId,quantity\n'+E.map(p=>p[0]+','+reste(p)).join('\n')+'\n',nc:E.length,
  txt:'Pièces à trouver pour '+S.n.nom+'\n'+L.map(p=>reste(p)+' x '+p[1]+' '+p[2]+', '+p[3].toLowerCase()+' (n° '+(S.n.sans?dessin(S.n,p[0]):p[0])+')').join('\n')+'\n'}}
async function copier(ta,dire){let ok=false;try{await navigator.clipboard.writeText(ta.value);ok=true}catch(e){}
 if(!ok){ta.focus();ta.select();ta.setSelectionRange(0,ta.value.length);try{ok=document.execCommand('copy')}catch(e){}}dire(ok?'C\'est copié !':'La liste est sélectionnée. Appuyez sur Ctrl et C pour la copier.',ok)}
function vueAchat(){const haut=el('div','pieces-haut'),tx=el('div','pieces-tx'),z=el('div','pieces-ach'),puces=el('div','pieces-puces pli');haut.append(onglets('achat'),tx);F.corps.append(haut,z);
 const faire=()=>{if(!touche)filtreM=defautM();const{T,D}=manque(),L=filtreM==='dit'&&D.length?D:T,k=somme(L,reste),X=exporter(L);tx.textContent=k?'À acheter : '+pl(k,'pièce')+(L.length>1?' ('+L.length+' sortes)':'')+(L===D&&D.length<T.length?(k>1?', celles que vous avez signalées':', celle que vous avez signalée'):''):'Il ne manque rien. Rien à acheter !';if(!k){z.replaceChildren();return}
  if(choix==='pab'&&!X.nc)choix='bl';const C={bl:['BrickLink',X.xml,'pieces-bricklink.xml','text/xml'],pab:['LEGO Pick a Brick',X.csv,'pieces-lego.csv','text/csv'],txt:['Texte simple',X.txt,'pieces.txt','text/plain']};
  puces.setAttribute('role','group');puces.setAttribute('aria-label','Où acheter ?');puces.replaceChildren(...Object.keys(C).filter(c=>c!=='pab'||X.nc).map(c=>{const b=bouton(C[c][0],()=>{choix=c;faire();[...puces.children].find(x=>x.ariaPressed==='true')?.focus()});b.setAttribute('aria-pressed',c===choix);return b}));
  const[,t,fic,type]=C[choix],ta=el('textarea'),m=el('p','pieces-dit'),act=el('div','act'),ol=el('ol');m.setAttribute('role','status');ta.readOnly=true;ta.spellcheck=false;ta.value=t;ta.setAttribute('aria-label','La liste à copier');ta.onfocus=()=>ta.select();const dire=(x,ok=true)=>{m.textContent=x;m.style.color=ok?'':'inherit'};
  ({bl:['Copiez la liste. Sur bricklink.com, connectez-vous, puis ouvrez le menu « Want » et « Upload ».','Choisissez « Upload BrickLink XML format » et collez la liste dans la grande case.','Vérifiez chaque pièce affichée par le site, puis ajoutez-les à votre liste.'],pab:['Enregistrez le fichier. Si c\'est bloqué, copiez la liste et collez-la dans un fichier nommé « pieces.csv ».'.replace(/« | »/g,x=>x.replace(' ','\u00a0')),'Sur lego.com, ouvrez « Pick a Brick » et cherchez le bouton pour envoyer une liste (« Upload list »). Il n\'existe pas dans tous les pays.','S\'il n\'est pas là, cherchez les pièces une par une avec leur numéro : c\'est le premier nombre de chaque ligne.'],txt:['Copiez la liste.','Collez-la dans un message ou imprimez-la.']})[choix].forEach(x=>ol.append(el('li','',x)));
  act.append(bouton('Copier la liste',()=>copier(ta,dire),'rg'),bouton('Enregistrer le fichier',()=>{try{const u=URL.createObjectURL(new Blob([t],{type})),a=el('a');a.href=u;a.download=fic;document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(u),2e4);dire('Le fichier « '+fic+' » part dans vos téléchargements. Rien ne vient ? Copiez la liste.')}catch(e){dire('Ici, l\'enregistrement est bloqué. Copiez la liste.',false)}}));
  const av=el('div','pieces-info');av.append(el('p','',choix==='pab'?'À relire avant d\'acheter : certaines pièces ne sont plus vendues par LEGO, et '+(L.length-X.nc?pl(L.length-X.nc,'sorte')+' de pièces sans numéro LEGO ne '+(L.length-X.nc>1?'sont':'est')+' pas dans ce fichier.':'un numéro peut avoir changé.'):choix==='bl'?'À relire avant d\'acheter, avec un adulte : les numéros sont trouvés automatiquement et l\'un d\'eux peut être faux. Si BrickLink refuse la liste, enlevez la ligne qu\'il montre.':'Comparez la forme et la couleur avant d\'acheter.'));
  const liste=(titre,A)=>{const d=el('div');d.append(el('p','',titre));const u=el('ul');u.append(...A.map(([p,b])=>el('li','',nomEntier(p)+(b.id?' (n° '+b.id+')':'')+'. '+b.avis)));d.append(u);return d};
  z.replaceChildren(puces,ol,act,m,ta,av,...(choix==='bl'?[...(X.voir.length?[liste('À vérifier de près sur le site :',X.voir)]:[]),...(X.hors.length?[liste('Pas dans la liste, à chercher vous-même :',X.hors)]:[])]:[]))};
 faire();vues.add(faire)}
/* ---- dans la fiche d'une pièce ---- */
const bf=el('div','pieces-fi');bf.hidden=true;$('dpd').after(bf);
let fRef='',idOuv=false;
function dansFiche(){const r=$('dpd').dataset.t,s=N3D.notice()?.type==='notice'&&actuel(),p=s&&s.ix.get(r);bf.hidden=!p;if(!p)return;if(fRef!==r){fRef=r;idOuv=false;dansFiche.b=null}
 const v=eu(p),d=dit(p),k=reste(p),en=v>0||d,o=[],f=document.activeElement?.dataset?.pf;
 if(d||(en&&k)){const nb=el('span','pieces-mq','Il en manque '+k),a=bouton('−',()=>signaler(p,k-1),'r','Il en manque une de moins'),z=bouton('+',()=>signaler(p,k+1),'r','Il en manque une de plus');a.dataset.pf='a';z.dataset.pf='z';z.disabled=k>=p[4];o.push(app(el('div','pieces-pm'),a,nb,z));
  const i=bouton(idOuv?'Cacher les idées':'Idées pour la remplacer',()=>{idOuv=!idOuv;dansFiche()});i.dataset.pf='i';i.setAttribute('aria-expanded',idOuv);const t=bouton('Voir les pièces manquantes',()=>{$('dp').close();ouvrir('manque')});t.dataset.pf='t';o.push(app(el('div','act'),i,t));if(idOuv)o.push(dansFiche.b??=blocIdees(r))}
 else{const b=bouton('Il m\'en manque',()=>{idOuv=false;signaler(p,1);dansFiche();bf.querySelector('[data-pf=z]')?.focus()});b.dataset.pf='m';if(en&&!k)o.push(el('span','','Vous en avez '+(p[4]>1?'assez':'une')+'.'));o.push(b)}
 bf.replaceChildren(...o);if(f)(bf.querySelector('[data-pf='+f+']:not(:disabled)')||bf.querySelector('button'))?.focus()}
fiches.add(()=>{if($('dp').open)dansFiche()});new MutationObserver(()=>dansFiche()).observe($('dpd'),{childList:true,attributes:true,attributeFilter:['data-t']});
$('dp').addEventListener('close',()=>{if(!F?.dlg.open)redire()});
/* ---- dans la liste de l'étape ---- */
N3D.sur('piece',(b,r)=>{const s=actuel(),p=s&&s.ix.get(r);if(p&&dit(p))b.lastElementChild?.append(el('small','pieces-mq','Il en manque '+reste(p)))});
N3D.sur('ouvrir',n=>{prendre(n);touche=false;filtreM='tout'});
N3D.outil({id:'pieces-prep',quand:'avant',accueil:true,nom:'Préparer les pièces',texte:'Cochez les pièces que vous avez avant de commencer.',icone:'<path d="M4 9l3 3 5-6M4 22l3 3 5-6M17 9h11M17 22h11"/>',action:()=>ouvrir('prep')});
N3D.outil({id:'pieces-manque',quand:'pendant',nom:'Pièces manquantes',texte:'Ce qu\'il vous manque, et comment l\'acheter ou le remplacer.',icone:'<circle cx="14" cy="14" r="9"/><path d="M21 21l7 7M14 9v6M14 19v.1"/>',action:()=>ouvrir('manque')});
}

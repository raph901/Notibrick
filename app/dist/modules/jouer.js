{ // Démonter, Construire à plusieurs, Temps
const {$,el,pl,svg}=N3D,calme=matchMedia('(prefers-reduced-motion:reduce)'),S=el('style'),sp='\u00a0';
const somme=(L,f)=>L.reduce((a,x)=>a+f(x),0),borne=(x,a,b)=>Math.min(b,Math.max(a,x)),notice=()=>{const n=N3D.notice();return n?.type==='notice'?n:null};
const bouton=(texte,action,classe)=>{const b=el('button',classe,texte);b.type='button';b.onclick=action;return b},dessin=(d,c)=>{const s=el('span',c);s.innerHTML=svg(d);return s};
/* choix entre plusieurs cartes (vrais boutons radio) */
let serie=0;
function choix(titre,L,valeur,change){const f=el('fieldset','jouer-ch'),nom='jouer-r'+(++serie);f.append(el('legend','',titre));
 for(const [v,t,d] of L){const l=el('label'),i=el('input'),s=el('span');i.type='radio';i.name=nom;i.checked=v===valeur;i.onchange=()=>change(v);s.append(el('b','',t),el('small','',d));l.append(i,s);f.append(l)}return f}
S.textContent=`
.jouer-ch{border:0;margin:0 0 22px;padding:0;display:grid;gap:10px;grid-template-columns:repeat(auto-fit,minmax(min(100%,300px),1fr))}.jouer-ch legend,.jouer-t{font:700 20px/1.2 "Red Hat Display",system-ui,sans-serif;margin:0 0 10px;padding:0}
.jouer-ch label{display:grid;grid-template-columns:24px minmax(0,1fr);gap:12px;align-items:center;border:1px solid var(--line);border-radius:10px;padding:14px;cursor:pointer}.jouer-ch label:has(:checked){border-color:var(--ink);box-shadow:inset 0 0 0 1px var(--ink)}.jouer-ch input{width:22px;height:22px;min-height:0;margin:0;padding:0;accent-color:var(--ink)}.jouer-ch b{display:block;font-size:17px;line-height:1.25}.jouer-ch small,.jouer-g{color:var(--mut);font-size:15px}.jouer-g{margin:0 0 20px;max-width:62ch}
.jouer-a{display:flex;flex-wrap:wrap;gap:10px;margin:4px 0 0}.jouer-a button{min-height:52px;font-size:17px}.jouer-bas{position:sticky;bottom:-24px;background:var(--bg);padding:10px 0;z-index:1}.jouer-cadre{border:1px solid var(--line);border-radius:12px;padding:18px;margin:0 0 22px}.jouer-cadre p{margin:0 0 14px}
#jouer-dem .dc.jouer-pas{padding:0;overflow:hidden;display:grid;grid-template:auto minmax(0,1fr) auto/minmax(0,1fr) 330px}
.jouer-h{grid-column:1/-1;padding:10px 20px;border-bottom:1px solid var(--line);font-weight:600;font-variant-numeric:tabular-nums}.jouer-j{height:10px;border-radius:5px;background:var(--line);overflow:hidden;margin-top:5px}.jouer-j i{display:block;height:100%;background:var(--red)}
.jouer-v{position:relative;overflow:hidden;background:var(--sc)}.jouer-v canvas{display:block;touch-action:none;position:absolute;inset:0}.jouer-v .lab b{display:block;font:700 20px/1.2 "Red Hat Display",system-ui,sans-serif}
.jouer-l{border-left:1px solid var(--line);padding:16px;overflow:auto;display:grid;gap:8px;align-content:start;grid-auto-rows:max-content}.jouer-l .p{width:100%}.jouer-s{display:flex;flex-wrap:wrap;gap:4px;margin-top:5px}.jouer-s span{background:var(--ink);color:var(--bg);border-radius:6px;padding:2px 8px;font-weight:600;font-size:14px;white-space:nowrap}
.jouer-c{border-radius:8px;padding:10px 12px;font-weight:600;border:2px solid var(--ink);line-height:1.3}.jouer-c.sac{display:grid;grid-template-columns:auto minmax(0,1fr);gap:10px;align-items:center}.jouer-n{display:grid;place-items:center;min-width:44px;height:44px;padding:0 8px;border-radius:8px;background:var(--ink);color:var(--bg);font:700 24px/1 "Red Hat Display",system-ui,sans-serif}
.jouer-f{grid-column:1/-1;display:grid;grid-template-columns:minmax(110px,1fr) 3fr;gap:10px;padding:10px 16px;border-top:1px solid var(--line)}.jouer-f button{min-height:60px;font-size:20px}.jouer-f button:first-child{font-size:18px}
.jouer-r{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,300px),1fr));gap:10px;margin:0 0 22px;padding:0;list-style:none}.jouer-r li{display:grid;grid-template-columns:auto minmax(0,1fr);gap:4px 12px;align-items:center;align-content:start;border:1px solid var(--line);border-radius:10px;padding:10px 12px}.jouer-r b{display:block;line-height:1.25}.jouer-r small{color:var(--mut);font-size:14px;display:block}.jouer-r details{grid-column:1/-1}.jouer-r summary{cursor:pointer;min-height:44px;display:flex;align-items:center;font-size:15px;text-decoration:underline}.jouer-r details div{font-size:15px;padding:2px 0}
.jouer-av{display:inline-grid;place-items:center;flex:none;width:52px;height:52px;border-radius:50%;background:var(--c);color:#fff}.jouer-av svg{width:68%;height:68%}
.jouer-eq{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,320px),1fr));gap:12px;margin:0 0 22px}.jouer-eq fieldset{border:1px solid var(--line);border-radius:12px;padding:14px;margin:0;display:grid;gap:12px}.jouer-eq legend{float:left;font-weight:600;padding:0;color:var(--mut);font-size:15px}.jouer-id{display:grid;grid-template-columns:auto minmax(0,1fr);gap:12px;align-items:end;clear:both}.jouer-id label{display:grid;gap:4px;font-size:15px}.jouer-id input{width:100%}.jouer-id .jouer-av{width:64px;height:64px}
.jouer-o{display:grid;grid-template-columns:repeat(8,minmax(0,44px));gap:6px}.jouer-o.co{grid-template-columns:repeat(6,minmax(0,44px))}.jouer-o button{padding:0;min-height:44px;display:grid;place-items:center;border-radius:8px}.jouer-o svg{width:28px;height:28px}.jouer-o.co button{background:var(--c);border-color:transparent;color:#fff}.jouer-o [aria-pressed=true]{outline:3px solid var(--ink);outline-offset:1px;border-color:transparent}
.jouer-nb{display:flex;gap:8px;margin:0 0 22px}.jouer-nb button{min-width:64px;min-height:56px;font-size:22px}.jouer-nb [aria-pressed=true]{background:var(--ink);color:var(--bg);border-color:var(--ink)}
.jouer-b{display:flex;flex-wrap:wrap;align-items:center;gap:8px 20px}.jouer-q{display:flex;flex:1 1 auto;flex-wrap:wrap;gap:8px 28px}.jouer-q>div{display:flex;align-items:center;gap:12px}.jouer-q b{display:block;font:700 22px/1.15 "Red Hat Display",system-ui,sans-serif;overflow-wrap:anywhere}.jouer-q small{display:block;font-size:15px;line-height:1.25;color:var(--mut)}
.jouer-k{display:flex;gap:6px}.jouer-k span.k{display:flex;align-items:center;gap:6px;border-radius:20px;padding:3px 10px 3px 3px;border:2px solid transparent;font-weight:600;font-variant-numeric:tabular-nums}.jouer-k .k.on{border-color:var(--c)}.jouer-k .jouer-av{width:30px;height:30px}
.jouer-x{display:flex;gap:8px}
.jouer-tp{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr));gap:12px;margin:0 0 20px}.jouer-tp div{border:1px solid var(--line);border-radius:12px;padding:16px}.jouer-tp b{display:block;font:700 32px/1.15 "Red Hat Display",system-ui,sans-serif}.jouer-tp span{color:var(--mut)}
.jouer-pt{list-style:none;margin:0 0 22px;padding:0}.jouer-pt li{display:flex;justify-content:space-between;gap:16px;border-top:1px solid var(--line);padding:11px 0}.jouer-pt li:last-child{border-bottom:1px solid var(--line)}.jouer-pt span:last-child{flex:none;font-weight:600;font-variant-numeric:tabular-nums}.jouer-pt .ok{color:var(--ok)}
.jouer-passe{width:min(480px,calc(100vw - 24px));text-align:center;padding:26px 22px}.jouer-passe h2{font-size:30px;margin-bottom:8px}.jouer-passe .rg{width:100%;min-height:60px;font-size:19px;margin-top:8px}.jouer-role{display:grid;grid-template-columns:72px minmax(0,1fr);gap:16px;align-items:center;text-align:left;border:1px solid var(--line);border-radius:12px;padding:14px;margin:12px 0}.jouer-role .jouer-av{width:72px;height:72px}.jouer-role b{display:block;font-size:20px;line-height:1.2}.jouer-role small{font-size:16px;color:var(--mut)}
@media(max-width:820px){.jouer-bas .rg{flex:1 0 100%}#reste{font-size:13.5px;white-space:nowrap}#jouer-dem .dc.jouer-pas{grid-template:auto minmax(0,1fr) auto auto/minmax(0,1fr)}.jouer-h{padding:8px 12px}.jouer-l{border:0;border-top:1px solid var(--line);padding:8px 12px;display:flex;align-items:stretch}.jouer-l .p{width:228px}.jouer-l>.jouer-c{flex:none;width:228px;font-size:14px;align-self:center}.jouer-l>.jouer-c:only-child{width:100%;font-size:16px}.jouer-f{padding:8px 12px;gap:8px}.jouer-f button{min-height:52px;font-size:18px}.jouer-f button:first-child{font-size:16px}
#bandeau:has(.jouer-b){padding:8px 12px}.jouer-b{gap:6px 8px;justify-content:space-between}.jouer-q{flex:1 1 100%;gap:6px 14px}.jouer-q b{font-size:18px}.jouer-q small{font-size:14px}.jouer-q .jouer-av{width:42px;height:42px}.jouer-q>div{gap:9px}.jouer-q>div.duo{flex:1 1 40%}.jouer-k{gap:0}.jouer-k span.k{padding:2px 7px 2px 2px;gap:4px;font-size:15px}.jouer-k .jouer-av{width:26px;height:26px}.jouer-x{gap:6px}.jouer-x button{padding:6px 10px;font-size:14px}}
@media(max-height:480px) and (min-width:560px){#jouer-dem .dc.jouer-pas{grid-template:auto minmax(0,1fr) auto/minmax(0,1fr) 240px}.jouer-l{display:grid;border-left:1px solid var(--line)}.jouer-l .p,.jouer-l>.jouer-c{width:auto}.jouer-f button{min-height:44px}.jouer-b{flex-wrap:nowrap}.jouer-q{flex:1 1 auto}}`;
document.head.append(S);

/* ======== temps : mesure silencieuse, estimation du temps restant ======== */
let tId='',tMem=null,cumul=0,vuA=0,pause=0,aff=0;
const maintenant=()=>Date.now(),estime=(no,n)=>15+12*somme(no.etapes[n-1][2],x=>x[1])+((no.G3.et[n-1].js||no.G3.et[n-1].j)?20:0),plafond=(no,n)=>borne(5*estime(no,n),180,1200);
/* vitesse : 1 = l'estimation de départ. On écarte les mesures les plus bizarres, et on part doucement. */
function vitesse(no){const v0=borne(tMem.lire('v',1000)/1000,.2,5);let L=[],moy=somme(no.etapes,e=>estime(no,e[0]))/no.N;for(const [n] of no.etapes){const s=tMem.lire('s'+n);if(s>0){const e=estime(no,n);L.push([borne(s/e,.2,5),e])}}
 L=L.slice(-80);if(L.length>7){L.sort((a,b)=>a[0]-b[0]);const k=Math.floor(L.length*.15);L=L.slice(k,L.length-k)}const w0=12*moy;return(v0*w0+somme(L,x=>x[0]*x[1]))/(w0+somme(L,x=>x[1]))}
const grain=m=>m<60?5:m<180?15:30,rond=m=>{const r=Math.round(m/grain(m))*grain(m);return Math.max(5,r)},heures=m=>m<60?m+sp+'min':Math.floor(m/60)+sp+'h'+(m%60?sp+String(m%60).padStart(2,'0'):'');
const environ=m=>m<4?'moins de 5'+sp+'min':'environ '+heures(rond(m));
const passe=()=>somme(Object.entries(tMem.r),([k,v])=>/^s\d+$/.test(k)?+v||0:0);
function resteMin(no){const f=new Set(N3D.etat().faites);return vitesse(no)*somme(no.etapes,e=>f.has(e[0])?0:estime(no,e[0]))/60}
function relever(){ // ajoute le temps écoulé depuis le dernier geste ; un très long silence compte comme une étape normale
 const t=maintenant(),no=notice();if(vuA&&no&&no.id===tId){const d=(t-vuA)/1000,n=N3D.etat().cur;if(d>0)cumul+=d>plafond(no,n)?estime(no,n):d}vuA=t}
const compter=oui=>{if(oui){vuA=maintenant()}else{relever();vuA=0}},actif=()=>{if(vuA&&maintenant()-vuA>900)relever()};
const veutCompter=()=>!pause&&!!tId&&document.visibilityState==='visible'&&!$('atelier').hidden;
for(const q of ['pointerdown','pointermove','keydown','wheel'])addEventListener(q,actif,{passive:true,capture:true});
document.addEventListener('visibilitychange',()=>{const v=veutCompter();if(v!==!!vuA)compter(v)});
const suspendre=oui=>{pause=Math.max(0,pause+(oui?1:-1));const v=veutCompter();if(v!==!!vuA)compter(v)};
function ouvreTemps(no){if(no.id!==tId){tMem?.oublier(afficheTemps);tId=no.id;cumul=0;aff=0;vuA=0;tMem=N3D.memoire('temps-'+tId,afficheTemps)}const v=veutCompter();if(v!==!!vuA)compter(v)}
function noteTemps(n){const no=notice();if(!no||no.id!==tId||!tMem)return;relever();if(!veutCompter())vuA=0;const s=cumul;cumul=0;if(s<Math.max(2,estime(no,n)*.12))return; // cochée sans la construire
 tMem.mettre('s'+n,Math.min(plafond(no,n),tMem.lire('s'+n)+s))}
function afficheTemps(){const no=notice(),r=$('reste');if(!no||no.id!==tId||!tMem)return;if(N3D.etat().faites.length>=no.N){aff=0;r.textContent='';return}
 const m=resteMin(no),c=m<4?1:rond(m);if(!aff||(c!==aff&&Math.abs(m-aff)>=.7*grain(Math.max(m,aff))))aff=c;const t='encore '+(aff===1?'moins de 5'+sp+'min':'environ '+heures(aff));if(r.textContent!==t)r.textContent=t}
function monTemps(){const no=notice();if(!no||!tMem)return;const f=N3D.fenetre({id:'jouer-tps',titre:'Mon temps',fermer:()=>f.corps.replaceChildren()}),fa=new Set(N3D.etat().faites),fini=fa.size>=no.N,v=vitesse(no),p=(passe()+(fini?0:cumul))/60,c=el('div','jouer-tp'),L=el('ul','jouer-pt');
 const bloc=(t,x)=>{const d=el('div');d.append(el('span','',t),el('b','',x));return d};
 c.append(bloc('Temps passé',p<1?'Moins d\'1'+sp+'min':heures(Math.round(p))),bloc('Temps restant',fini?'Terminé':aff===1?'Moins de 5'+sp+'min':'Environ '+heures(aff||rond(resteMin(no)))));
 no.parties.forEach(([a,nom],i)=>{const b=no.parties[i+1]?.[0]||no.N+1,E=no.etapes.filter(e=>e[0]>=a&&e[0]<b),r=E.filter(e=>!fa.has(e[0])),li=el('li');li.append(el('span','',nom),r.length?el('span','',environ(v*somme(r,e=>estime(no,e[0]))/60)):el('span','ok','Faite ✓'));L.append(li)});
 f.corps.replaceChildren(c,el('p','jouer-g','L\'application compte le temps toute seule, sans les pauses. Plus vous construisez, plus le temps restant est juste.'),el('h3','jouer-t','Temps qu\'il reste pour chaque partie'),L);f.ouvrir()}
N3D.outil({id:'temps',quand:'pendant',nom:'Mon temps',texte:'Le temps passé et le temps qu\'il reste.',icone:'<circle cx="16" cy="18" r="11"/><path d="M16 11v7l5 3M13 3h6M16 3v4"/>',si:()=>!!notice(),action:monTemps});

/* ======== construire à plusieurs ======== */
const COULEURS=[['Bleu','#1f5fa8'],['Orange','#ad4c06'],['Vert','#1b6b34'],['Violet','#6b3fa0'],['Rose','#b0307a'],['Turquoise','#0d6a72']];
const oeil='M12 17v.1M20 17v.1';
const ANIMAUX=[['Chat','<path d="M6 15V5l6 4h8l6-4v10c0 7-4 12-10 12S6 22 6 15z"/><path d="'+oeil+'M14.500 21l1.500 1.300 1.500-1.300M1.500 18l3 .6M1.500 23l3-.6M30.500 18l-3 .6M30.500 23l-3-.6"/>'],
['Lapin','<path d="M12 13C8 8 8 2 11 2s4 5 4 10M20 13c4-5 4-11 1-11s-4 5-4 10"/><circle cx="16" cy="20.500" r="8.500"/><path d="M12.500 19v.1M19.500 19v.1M16 22.500v2.500M14.500 22.500h3"/>'],
['Ours','<circle cx="7.500" cy="8.500" r="4"/><circle cx="24.500" cy="8.500" r="4"/><circle cx="16" cy="17" r="11" fill="currentColor" fill-opacity=".18"/><ellipse cx="16" cy="21.500" rx="4.500" ry="3.500"/><path d="M11.500 14.500v.1M20.500 14.500v.1M16 20v1.500"/>'],
['Poisson','<path d="M2 16c6-10 16-10 21 0-5 10-15 10-21 0z"/><path d="M23 16l7-6v12zM8 14v.1M14 11c2 3 2 7 0 10"/>'],
['Papillon','<path d="M16 14C13 5 3 4 3 10c0 5 6 7 13 6 7 1 13-1 13-6 0-6-10-5-13 4zM16 16c-7 0-9 4-8 8 1 3 7 3 8-4 1 7 7 7 8 4 1-4-1-8-8-8zM16 12v10M16 12l-3-6M16 12l3-6"/>'],
['Fusée','<path d="M16 2c5 4 7 10 7 18H9c0-8 2-14 7-18z"/><circle cx="16" cy="12" r="2.500"/><path d="M9.500 14L5 19v6l5-5M22.500 14l4.500 5v6l-5-5M13 24l3 6 3-6"/>'],
['Étoile','<path d="M16 3l4 9 9.500 1-7 6.500 2 9.500-8.500-5-8.500 5 2-9.500-7-6.500 9.500-1z"/>'],
['Cœur','<path d="M16 28C7 21 3 16 3 11a6.500 6.500 0 0 1 13-2 6.500 6.500 0 0 1 13 2c0 5-4 10-13 17z"/>']];
/* prénoms : 10 lettres au plus, 5 lettres par nombre (63 signes possibles, 63^5 < 999 999 999) */
const SIGNES='abcdefghijklmnopqrstuvwxyzàâäáãåçéèêëíìîïñóòôöõøúùûüýÿœæß-\' .',lettres=t=>[...t.normalize('NFC').toLowerCase().replace(/’/g,'\'')].flatMap(c=>SIGNES.includes(c)?[c]:[...c.normalize('NFD').replace(/[\u0300-\u036f]/g,'')].filter(x=>SIGNES.includes(x)));
const coder=t=>{const L=lettres(t.trim()).slice(0,10),o=[0,0];for(let k=0;k<2;k++)for(let i=0;i<5;i++)o[k]=o[k]*63+(L[k*5+i]?SIGNES.indexOf(L[k*5+i])+1:0);return o};
const decoder=(a,b)=>{let o='';for(let x of [a,b]){const L=[];for(let i=0;i<5;i++){L.unshift(x%63);x=Math.floor(x/63)}o+=L.map(k=>k?SIGNES[k-1]||'':'').join('')}return o.trim().replace(/(^|[\s-])(\S)/g,(_,a,c)=>a+c.toUpperCase())};
/* mémoire : on, nb, mode (1 chacun son tour, 2 un cherche un construit), tour, pos (étapes depuis l'échange), c1 a1 p1 q1…, e<étape> = pos*100+(chercheur+1)*10+constructeur+1 */
N3D.jouer={COULEURS,ANIMAUX,coder,decoder,dessin,arreter:()=>{if(eMem&&jeu()){eMem.mettre('on',0);voirJeu()}},regler:()=>reglerJeu()};
let eId='',eMem=null,etapeVue=null,dernier='';const bande=el('div','jouer-b');bande.setAttribute('role','group');bande.setAttribute('aria-label','Jeu à plusieurs');
const joueurs=()=>Array.from({length:borne(eMem.lire('nb',2),2,4)},(_,i)=>{const a=eMem.lire('a'+(i+1),i)%ANIMAUX.length,c=eMem.lire('c'+(i+1),i)%COULEURS.length;return{i,a,c,p:decoder(eMem.lire('p'+(i+1)),eMem.lire('q'+(i+1)))}}),nomJ=j=>j.p||ANIMAUX[j.a][0];
const avatar=j=>{const s=dessin(ANIMAUX[j.a][1],'jouer-av');s.style.setProperty('--c',COULEURS[j.c][1]);return s},jeu=()=>!!eMem&&!!eMem.lire('on');
const equipe=()=>{const nb=joueurs().length,duo=eMem.lire('mode',1)===2,t=eMem.lire('tour')%nb;return{nb,duo,t,cherche:duo?t:-1,construit:duo?(t+1)%nb:t}};
function comptes(){const o=joueurs().map(()=>({fait:0,cherche:0}));N3D.etat().faites.forEach(n=>{const v=eMem.lire('e'+n);if(v){const c=o[v%10-1],s=o[Math.floor(v/10)%10-1];if(c)c.fait++;if(s)s.cherche++}});return o}
function ouvreJeu(no){if(no.id!==eId){eMem?.oublier(voirJeu);eId=no.id;eMem=N3D.memoire('equipe-'+eId,voirJeu)}}
function noteJeu(n,faite){const k='e'+n;if(!faite){const v=eMem.lire(k);if(!v)return;eMem.mettre(k,null);if(jeu()){const e=equipe(),b=v%10-1,s=Math.floor(v/10)%10-1;eMem.mettre('tour',(e.duo?(s>=0?s:b+e.nb-1):b)%e.nb);eMem.mettre('pos',e.duo?Math.floor(v/100)%5:0)}return}
 if(!jeu())return;const e=equipe(),pos=e.duo?eMem.lire('pos')%5:0;eMem.mettre(k,pos*100+(e.cherche+1)*10+e.construit+1);if(e.duo&&pos<4)eMem.mettre('pos',pos+1);else suivant()}
const suivant=()=>{const e=equipe();eMem.mettre('tour',(e.t+1)%e.nb);eMem.mettre('pos',0)};
function zeroJeu(){if(!eMem||!Object.keys(eMem.r).length)return;for(const k of Object.keys(eMem.r))if(/^e\d+$/.test(k))delete eMem.r[k];eMem.mettre('tour',0);eMem.mettre('pos',0)}
const cacheBande=()=>{bande.remove();const b=$('bandeau');if(!b.children.length)b.hidden=true};
/* un seul écran : quand le tour change, une grande annonce dit à qui passer l'écran et quoi faire */
const relais=el('dialog','jouer-passe');relais.setAttribute('aria-live','assertive');document.body.append(relais);relais.addEventListener('cancel',e=>e.preventDefault());
function annoncer(){const e=equipe(),J=joueurs(),cle=e.duo+'/'+e.t;if(cle===dernier)return;const debut=!dernier;dernier=cle;if(document.querySelector('dialog[open]:not(.jouer-passe)')){dernier='';return}
 const a=J[e.construit],b=e.duo?J[e.cherche]:null,role=(j,t,s)=>{const d=el('div','jouer-role'),w=el('span');w.append(el('b','',t),el('small','',s));d.append(avatar(j),w);return d},r=el('div');
 if(e.duo)r.append(role(b,nomJ(b)+' cherche','Trouve les pièces de la liste et donne-les.'),role(a,nomJ(a)+' construit','Tient l\'écran, pose les pièces, puis appuie sur le bouton rouge.'));
 else r.append(role(a,nomJ(a)+' construit','Prends les pièces, pose-les, puis appuie sur le bouton rouge.'),el('p','jouer-g',J.length>2?'Les autres regardent et peuvent aider à trouver les pièces.':nomJ(J.find(j=>j!==a))+' regarde et peut aider à trouver les pièces.'));
 relais.replaceChildren(el('h2','',e.duo?(debut?'Voici vos rôles':'On échange les rôles'):debut?nomJ(a)+' commence':'Au tour de '+nomJ(a)),el('p','jouer-g',debut&&!e.duo?'Donnez l\'écran à '+nomJ(a)+'.':e.duo?'Donnez l\'écran à '+nomJ(a)+'. Vous échangerez dans 5 étapes.':'Bien joué ! Passez l\'écran à '+nomJ(a)+'.'),r,bouton('Je suis '+nomJ(a)+', c\'est parti',()=>relais.close(),'rg'));relais.showModal()}
function voirJeu(){const no=notice();if(!no||no.id!==eId||!jeu()){dernier='';if(bande.isConnected)cacheBande();return}
 if(N3D.etat().faites.length<no.N&&!$('atelier').hidden)setTimeout(()=>{if(jeu()&&!N3D.mene)annoncer()},60);
 const e=equipe(),J=joueurs(),C=comptes(),et=N3D.etat(),fini=et.faites.length>=no.N,v=etapeVue||{n:et.cur,ph:0,phases:1},faite=et.faites.includes(v.n),q=el('div','jouer-q'),k=el('div','jouer-k'),x=el('div','jouer-x');q.setAttribute('role','status');
 const nb=somme(no.etapes[v.n-1][2],y=>y[1]),qui=(j,t,s,c)=>{const d=el('div',c),w=el('span');w.append(el('b','',t),el('small','',s));d.append(avatar(j),w);return d};
 const parti=et.faites.includes(v.n)&&eMem.lire('e'+v.n)%10-1,par=J[parti],dejaFaite='Cette étape est déjà faite'+(faite&&par?', par '+nomJ(par):'')+'.';
 if(fini){const m=Math.max(...C.map(c=>c.fait));q.append(qui(J[C.findIndex(c=>c.fait===m)],'Bravo, vous avez réussi ensemble !','Voici les étapes construites par chacun.'))}
 else if(!e.duo){const j=J[e.construit],s=faite?dejaFaite:v.phases>1?'Partie '+(v.ph+1)+' sur '+v.phases+' : le tour change quand toute l\'étape est finie.':nb?(nb>1?'Prends les '+nb+' pièces et pose-les.':'Prends la pièce et pose-la.'):'Assemble comme sur la vue 3D.';q.append(qui(j,nomJ(j)+', c\'est à toi !',s))}
 else{const r=5-eMem.lire('pos')%5,a=J[e.cherche],b=J[e.construit];q.append(qui(a,nomJ(a)+' cherche',faite?'Étape déjà faite.':nb?(nb>1?'Trouve les '+nb+' pièces.':'Trouve la pièce.'):'Rien à chercher ici.','duo'),qui(b,nomJ(b)+' construit','On échange '+(r>1?'dans '+r+' étapes.':'après cette étape.'),'duo'))}
 J.forEach(j=>{const s=el('span','k'+(!fini&&(j.i===e.construit||j.i===e.cherche)?' on':'')),t=nomJ(j)+' : '+pl(C[j.i].fait,'étape')+' construite'+(C[j.i].fait>1?'s':'');s.style.setProperty('--c',COULEURS[j.c][1]);s.setAttribute('role','img');s.ariaLabel=s.title=t;s.append(avatar(j),el('span','',C[j.i].fait));k.append(s)});
 const act=document.activeElement?.dataset?.jouer,pa=bouton(e.duo?'Échanger':'Passer',()=>{suivant();voirJeu()}),ar=bouton('Arrêter',()=>{eMem.mettre('on',0);voirJeu();$('fait').focus()});pa.dataset.jouer='p';pa.ariaLabel=e.duo?'Échanger les rôles':'Passer son tour';ar.dataset.jouer='a';if(!fini)x.append(pa);x.append(ar);
 const sig=q.textContent+J.map(j=>j.a+'.'+j.c);bande.replaceChildren(bande.sig===sig?bande.firstElementChild:q,k,x);bande.sig=sig; // le texte n'est relu à voix haute que s'il change
 const b=$('bandeau');if(bande.parentNode!==b)b.append(bande);b.hidden=false;if(act)bande.querySelector('[data-jouer='+act+']')?.focus()}
function reglerJeu(){const no=notice();if(!no||!eMem)return;const enJeu=jeu(),d={nb:borne(eMem.lire('nb',2),2,4),mode:eMem.lire('mode',1)===2?2:1,j:[0,1,2,3].map(i=>({a:eMem.lire('a'+(i+1),i)%ANIMAUX.length,c:eMem.lire('c'+(i+1),i)%COULEURS.length,p:decoder(eMem.lire('p'+(i+1)),eMem.lire('q'+(i+1)))}))};
 const f=N3D.fenetre({id:'jouer-eq',titre:'Construire à plusieurs',fermer:()=>f.corps.replaceChildren()}),nb=el('div','jouer-nb'),eq=el('div','jouer-eq'),a=el('div','jouer-a jouer-bas');nb.setAttribute('role','group');nb.setAttribute('aria-label','Nombre de personnes');
 const nombres=()=>nb.replaceChildren(...[2,3,4].map(n=>{const b=bouton(n,()=>{d.nb=n;nombres();cartes();nb.children[n-2].focus()});b.ariaPressed=d.nb===n;b.ariaLabel=n+' personnes';return b}));
 const cartes=()=>eq.replaceChildren(...d.j.slice(0,d.nb).map((j,i)=>{const s=el('fieldset'),id=el('div','jouer-id'),l=el('label','','Prénom, si vous voulez'),t=el('input');t.maxLength=10;t.autocomplete='off';t.spellcheck=false;t.value=j.p;t.placeholder=ANIMAUX[j.a][0];t.oninput=()=>j.p=t.value;l.append(t);id.append(avatar(j),l);
  const rang=(L,cle,c,quoi)=>{const g=el('div','jouer-o '+c);g.setAttribute('role','group');g.setAttribute('aria-label',quoi);L.forEach(([nom,x],k)=>{const b=bouton('',()=>{const o=d.j.find(y=>y!==j&&y[cle]===k);if(o)o[cle]=j[cle];j[cle]=k;cartes();eq.children[i].querySelectorAll('.jouer-o'+(c?'.co':':not(.co)')+' button')[k].focus()});b.ariaLabel=b.title=nom;b.ariaPressed=j[cle]===k;if(c)b.style.setProperty('--c',x);else b.innerHTML=svg(x);g.append(b)});return g};
  s.append(el('legend','','Personne '+(i+1)),id,rang(COULEURS,'c','co','Couleur'),rang(ANIMAUX,'a','','Dessin'));return s}));
 nombres();cartes();
 const go=()=>{eMem.mettre('nb',d.nb);eMem.mettre('mode',d.mode);d.j.forEach((j,i)=>{const [p,q]=coder(j.p);Object.entries({a:j.a,c:j.c,p,q}).forEach(([k,v])=>eMem.mettre(k+(i+1),v))});if(eMem.lire('tour')>=d.nb)eMem.mettre('tour',0);if(!enJeu)eMem.mettre('pos',0);eMem.mettre('on',1);f.fermer();voirJeu()};
 a.append(bouton(enJeu?'Continuer à jouer':'C\'est parti',go,'rg'));if(enJeu)a.append(bouton('Arrêter le jeu',()=>{eMem.mettre('on',0);f.fermer();voirJeu()}));const deja=somme(comptes(),c=>c.fait),z=deja?bouton('Remettre les comptes à zéro',()=>{zeroJeu();z.textContent='Les comptes sont à zéro';z.disabled=true;voirJeu()}):null;if(z)a.append(z);
 f.corps.replaceChildren(el('h3','jouer-t','Combien êtes-vous ?'),nb,el('h3','jouer-t','Qui joue ?'),eq,choix('Comment jouer ?',[[1,'Chacun son tour','Une étape chacun, puis on passe à la personne suivante.'],[2,'Un cherche, un construit','Une personne trouve les pièces, une autre les pose. On échange toutes les 5 étapes.']],d.mode,v=>d.mode=v),a);f.ouvrir();f.corps.scrollTop=0}

/* ======== démonter ======== */
let demOuvert=false,vue=null,boite=null,dem=null,anim=0,cle='',ouvre=0;
/* suite des étapes à défaire, de la dernière à la première */
function suite(no,dep){const o=[];for(let n=dep;n>0;n--){const q=no.etapes[n-1][2],j=N3D.trois.joints(no.G3.et[n-1]);if(q.length||j.length)o.push({n,q,j,nb:somme(q,x=>x[1])})}let t=0;o.forEach(x=>{x.avant=t;t+=x.nb});o.total=t;return o}
/* sacs par partie de la notice, numérotés dans l'ordre de construction */
function sacsParties(no){const o=[];no.parties.forEach(([a,nom],i)=>{const b=no.parties[i+1]?.[0]||no.N+1,nb=somme(no.etapes,e=>e[0]>=a&&e[0]<b?somme(e[2],x=>x[1]):0);if(nb)o.push({n:o.length+1,a,b,nom})});return o}
/* sachets du set : chaque pièce va dans un sachet où il en manque encore ; le surplus (pièces en plus du set) va à part (0) */
function repartir(set,L){const al=set.alias||{},ix=new Map(set.pieces.map((p,i)=>[p[0],i])),cap=set.sacs.filter(s=>+s.n).map(s=>({n:+s.n,r:new Map(s.p)}));
 for(const e of L){const pris=new Set();e.sacs=e.q.map(([ref,q])=>{const i=ix.get(al[ref]??ref),o=[];let r=q;const C=cap.filter(s=>s.r.get(i)>0),met=(s,k)=>{s.r.set(i,s.r.get(i)-k);pris.add(s.n);o.push([s.n,k]);r-=k};
   const un=C.find(s=>pris.has(s.n)&&s.r.get(i)>=r)||C.find(s=>s.r.get(i)>=r);if(un)met(un,r);else for(const s of C){if(!r)break;met(s,Math.min(r,s.r.get(i)))}
   if(r)o.push([0,r]);return o.sort((a,b)=>(a[0]||99)-(b[0]||99))})}return cap}
const nomSac=n=>n?'Sachet '+n:'À part',memDem=()=>dem.mem,enCours=()=>{const m=memDem(),d=m.lire('dep');return d>0&&d<=dem.no.N&&(m.lire('mode')===2||dem.setId)?d:0};
async function demonter(){const no=notice();if(!no?.pret3d)return;const moi=++ouvre,z=N3D.catalogue().find(c=>c.id===no.cat?.set&&c.type==='sachets');
 const f=N3D.fenetre({id:'jouer-dem',titre:'Démonter',fermer:fermeDem});if(dem)dem.mem.oublier(recuDem);dem={no,f,setId:z?z.id:'',set:null,parties:sacsParties(no),mem:N3D.memoire('demonte-'+no.id,recuDem),ecran:''};if(!demOuvert){demOuvert=true;suspendre(true)}f.corps.className='dc';f.corps.replaceChildren(el('p','jouer-g','Chargement…'));f.ouvrir();
 if(z)try{dem.set=await N3D.donnees(z)}catch(e){}if(moi!==ouvre||!dem)return;accueilDem()}
function fermeDem(){if(!dem)return;ouvre++;cancelAnimationFrame(anim);dem.mem.oublier(recuDem);dem.f.corps.replaceChildren();dem.f.corps.className='dc';dem=null;cle='';if(vue){vue.vide();vue.pts=null;vue.d()}demOuvert=false;suspendre(false)}
function recuDem(){if(!dem)return;if(dem.ecran==='pas'||dem.ecran==='fin'){if(enCours())lance(false);else accueilDem()}else if(dem.ecran==='accueil')accueilDem()}
function prepare(){const m=memDem(),mode=m.lire('mode',2),dep=enCours();dem.mode=mode;dem.dep=dep;dem.L=suite(dem.no,dep);dem.cap=mode===1&&dem.set?repartir(dem.set,dem.L):null}
/* premier écran : reprendre, ou choisir quoi démonter et où ranger */
function accueilDem(neuf){dem.ecran='accueil';cancelAnimationFrame(anim);const {no,f,set,setId,parties}=dem,c=f.corps,o=[],d0=enCours();c.className='dc';
 if(d0&&!neuf){const m=memDem();prepare();const k=borne(m.lire('pas'),0,dem.L.length),nb=k<dem.L.length?dem.L[k].avant:dem.L.total,b=el('div','jouer-cadre'),a=el('div','jouer-a'),bloque=dem.mode===1&&!set;
  b.append(el('h3','jouer-t',k<dem.L.length?'Un démontage est commencé':'Le démontage est terminé'),el('p','',pl(nb,'pièce')+' retirée'+(nb>1?'s':'')+' sur '+dem.L.total+'. Rangement : '+(dem.mode===1?'sachets du set '+setId:'un sac par partie')+'.'));
  if(bloque)b.append(el('p','','La liste des sachets du set '+setId+' ne se charge pas. Vérifiez la connexion, puis réessayez.'));
  const g=bouton(bloque?'Réessayer':k<dem.L.length?'Continuer':'Voir le rangement',bloque?demonter:()=>lance(true),'rg');a.append(g,bouton('Recommencer un démontage',()=>accueilDem(true)));b.append(a);c.replaceChildren(b);g.focus();return}
 const faites=N3D.etat().faites,der=faites.length&&faites.length<no.N?Math.max(...faites):0,v={dep:der||no.N,mode:set?1:2};
 if(der)o.push(choix('Que voulez-vous démonter ?',[[der,'Ce que j\'ai construit','Le modèle est monté jusqu\'à l\'étape '+der+'.'],[no.N,'Le modèle entier','Il est fini, les '+no.N+' étapes sont faites.']],v.dep,x=>{v.dep=x;dit()}));
 if(set)o.push(choix('Où ranger les pièces ?',[[1,'Dans les sachets du set '+setId,'Chaque pièce retourne avec celles de son sachet d\'origine.'],[2,'Dans un sac par partie','Pratique pour reconstruire ce modèle plus tard.']],v.mode,x=>{v.mode=x;dit()}));
 const p=el('p','jouer-g'),dit=()=>{const k=v.mode===1?set.sacs.filter(s=>+s.n).length:parties.filter(s=>s.a<=v.dep).length;p.textContent='Préparez '+pl(k,'sac')+' ou '+pl(k,'boîte')+(k>1?', et écrivez dessus les numéros de 1 à '+k+'.':'.')+' L\'application vous dira où va chaque pièce.'+(v.mode===1?' Gardez aussi un petit sac à part pour les pièces en plus.':'')};dit();
 const a=el('div','jouer-a jouer-bas'),go=bouton('Commencer',()=>{const m=memDem();m.mettre('dep',v.dep);m.mettre('mode',v.mode);m.mettre('pas',0);lance(true)},'rg');a.append(go);if(d0)a.append(bouton('Garder le démontage commencé',()=>accueilDem()));
 const i=el('p','jouer-g','On défait le modèle à l\'envers. Vos étapes cochées ne changent pas. Vous pouvez arrêter et reprendre plus tard.');c.replaceChildren(i,...o,...(setId&&!set?[el('p','jouer-g','La liste des sachets du set '+setId+' ne se charge pas : le rangement se fait par partie.')]:[]),p,a);c.scrollTop=0;go.focus({preventScroll:true})}
function lance(bouge){prepare();if(dem.mode===1&&!dem.cap)return accueilDem();const k=borne(memDem().lire('pas'),0,dem.L.length);if(k>=dem.L.length)return finDem();if(dem.ecran!=='pas')cadrePas();pas(k,bouge)}
/* écran d'une étape à défaire */
function cadrePas(){dem.ecran='pas';const c=dem.f.corps,h=el('div','jouer-h'),ht=el('span'),j=el('div','jouer-j'),ji=el('i'),l=el('div','jouer-l'),ft=el('div','jouer-f'),rt=bouton('Retour',recule),ok=bouton('C\'est retiré',avance,'rg');c.className='dc jouer-pas';c.scrollTop=0;
 j.append(ji);h.append(ht,j);l.tabIndex=-1;l.setAttribute('role','region');l.setAttribute('aria-label','Pièces à retirer');ft.append(rt,ok);
 if(!boite){boite=el('div','jouer-v');const lab=el('div','lab'),out=el('div','out');lab.setAttribute('role','status');lab.append(el('b'),el('small'));out.append(bouton('Recentrer',()=>{vue.touche=false;vue.centre()}),bouton('Rejouer',rejouer));boite.append(lab,out)}
 c.replaceChildren(h,boite,l,ft);dem.ui={ht,ji,l,rt,ok};if(!vue){vue=new N3D.trois.Vue(boite);vue.mi=9.5}vue.taille();ok.focus()}
const etiquette=(a,b)=>{const l=boite.querySelector('.lab');l.firstChild.textContent=a;l.lastChild.textContent=b};
function pas(k,bouge){dem.k=k;const {no,L,mode,ui,parties}=dem,e=L[k],n=e.n,et=no.G3.et[n-1],tot=L.total,sous=e.j.length?no.sous[e.j[0][0]]||'le montage':'',F=N3D.trois.phases(n),fin=F.at(-1).fin&&et.mini,lots=fin?somme(et.mini,m=>1+(m.b||[]).length):0,part=no.parties.filter(p=>p[0]<=n).at(-1);
 ui.ht.textContent=pl(e.avant,'pièce')+' retirée'+(e.avant>1?'s':'')+' sur '+tot;ui.ji.style.width=e.avant/tot*100+'%';ui.rt.disabled=!k;ui.ok.textContent=e.j.length&&!e.nb?'C\'est détaché':'C\'est retiré';
 const ou=et.s===no.princ||!no.sous[et.s]?part?.[1]:no.sous[et.s];etiquette(e.j.length?'On détache : '+sous:'On retire '+pl(e.nb,'pièce'),'Étape '+n+(ou?', '+ou:'')+(no.fois[et.s]>1?', à défaire '+no.fois[et.s]+' fois':''));
 const o=[],note=t=>el('div','jouer-c',t),s=parties.find(s=>n>=s.a&&n<s.b);
 if(e.j.length)o.push(note(e.j.length>1?'Détachez les '+e.j.length+' « '+sous+' » en gardant chaque bloc entier. On les démonte juste après.':'Détachez ce bloc en le gardant entier. On le démonte juste après.'));
 if(mode===2&&e.nb&&s){const d=el('div','jouer-c sac'),der=!L.slice(k+1).some(x=>x.nb&&x.n>=s.a);d.append(el('span','jouer-n',s.n),el('span','','Mettez '+(e.nb>1?'ces pièces':'cette pièce')+' dans le sac '+s.n+'.'+(der?' Ensuite, ce sac est complet : fermez-le.':'')));o.push(d)}
 if(lots)o.push(note(lots>1?'Il y a '+lots+' petits montages. Retirez chacun en un seul bloc, puis défaites-les.':'Le petit montage part en un seul bloc. Défaites-le ensuite.'));
 e.q.forEach(([ref,q],i)=>{const p=no.pieces.find(x=>x[0]===ref),b=bouton('',()=>N3D.fiche(ref),'p'),d=el('span');d.append(el('b','',q+'× '),p[1]+' '+p[2],el('small','',p[3]));if(mode===1){const g=el('span','jouer-s');e.sacs[i].forEach(([m,x])=>g.append(el('span','',nomSac(m)+' : '+x)));d.append(g)}b.append(N3D.vignette(ref),d);o.push(b)});
 ui.l.replaceChildren(...o);ui.l.scrollTop=ui.l.scrollLeft=0;montre3d(n,bouge)}
function montre3d(n,bouge){cancelAnimationFrame(anim);const T=N3D.trois,no=dem.no,e=no.G3.et[n-1],reste=T.plat(e.s,n-1),neuf=T.neuves(n),N=[],S1=[],c=no.id+e.s+'/'+e.q,V3=THREE.Vector3;vue.vide();vue.tourne(e.q);if(c!==cle){cle=c;vue.touche=false}
 if(reste.length){const g=T.fusion(reste,{dim:.4});T.ordre(g,0);vue.g.add(g)}
 const F=T.phases(n),fin=F.at(-1).fin,lot=new Map(),vus=new Set(),bb=L=>{const b=new THREE.Box3();L.forEach(x=>b.union(T.geo(x.ref).b.clone().applyMatrix4(x.m)));return b.getSize(new V3()).length()};let ordre=neuf.map((_,i)=>i);
 if(e.mini&&fin)e.mini.forEach(m=>[m.e.flat().map(x=>x[0]),...(m.b||[])].forEach(g=>g.forEach(i=>lot.set(i,g))));
 else if(e.mini){ordre=[];F.forEach(f=>f.L?.forEach(([i,x,y,z])=>{neuf[i].d=[x,y,z];ordre.push(i)}))}
 for(const i of ordre){const x=neuf[i],g=lot.get(i);let k;if(!g){k=T.seule(x);k.userData.D=3.2}else{if(vus.has(g))continue;vus.add(g);const L=g.map(j=>neuf[j]);k=T.fusion(L);k.userData.D=3.2+bb(L)*.3}k.userData.d=x.d;N.push(k)}
 for(const j of T.joints(e)){const L=T.plat(j[0],n,[],T.mat4(j[1],j.slice(2,5))),k=T.fusion(L);S1.push(...L);k.userData.d=j.slice(5,8);k.userData.D=Math.min(14,4+bb(L)*.45);N.push(k)}
 N.reverse().forEach(k=>{k.userData.neuf=1;T.ordre(k,2);k.userData.p0=k.position.clone();vue.g.add(k)});dem.N=N;dem.parti=false;
 const tout=[...reste,...neuf,...S1];vue.poser(tout);vue.az=e.a;vue.el=e.l??36;vue.cadre(tout,[...neuf,...S1]);vue.taille();if(!vue.touche)vue.centre();bRejouer();vue.d();setTimeout(()=>{if(dem)vue.d()},500);if(bouge)anime()}
const bRejouer=()=>{boite.querySelectorAll('.out button')[1].textContent=calme.matches?(dem.parti?'Voir avant':'Voir après'):'Rejouer'},place=()=>dem.N.forEach(k=>{k.visible=true;k.position.copy(k.userData.p0)});
/* les pièces entourées restent un instant en place, puis partent l'une après l'autre */
function anime(){cancelAnimationFrame(anim);if(!dem?.N?.length||calme.matches)return;const N=dem.N,le=N3D.regle('lent')?2:1,t0=performance.now(),D1=900*le,DE=N.length>1?Math.min(600,4500/N.length)*le:0;place();
 const f=t=>{let fini=true;N.forEach((k,i)=>{const x=borne((t-t0-900*le-i*DE)/D1,0,1);if(x<1)fini=false;k.visible=x<1;const s=k.userData.D*x*x*(1.6-.6*x),d=k.userData.d,p=k.userData.p0;k.position.set(p.x+d[0]*s,p.y+d[1]*s,p.z+d[2]*s)});vue.d();if(!fini)anim=requestAnimationFrame(f)};anim=requestAnimationFrame(f)}
function rejouer(){if(!dem)return;if(calme.matches){dem.parti=!dem.parti;dem.N.forEach(k=>k.visible=!dem.parti);bRejouer();vue.d()}else anime()}
function avance(){if(dem?.ecran!=='pas')return;memDem().mettre('pas',dem.k+1);dem.k+1<dem.L.length?pas(dem.k+1,true):finDem()}
function recule(){if(dem?.ecran==='fin'){memDem().mettre('pas',dem.L.length-1);lance(true)}else if(dem?.ecran==='pas'&&dem.k>0){memDem().mettre('pas',dem.k-1);pas(dem.k-1,true);if(!dem.k)dem.ui.ok.focus()}}
/* fin : ce qu'il y a dans chaque sachet */
function finDem(){dem.ecran='fin';cancelAnimationFrame(anim);vue?.vide();const {no,L,mode,set,parties,f}=dem,c=f.corps,ul=el('ul','jouer-r'),a=el('div','jouer-a'),n=new Map();c.className='dc';
 L.forEach(e=>{if(mode===1)e.sacs.forEach(g=>g.forEach(([s,q])=>n.set(s,(n.get(s)||0)+q)));else if(e.nb){const s=parties.find(s=>e.n>=s.a&&e.n<s.b).n;n.set(s,(n.get(s)||0)+e.nb)}});
 const ligne=(num,t,d)=>{const li=el('li'),x=el('div');x.append(el('b','',t),el('small','',d));li.append(el('span','jouer-n',num),x);ul.append(li);return li};let manque=0;
 if(mode===1){for(const s of dem.cap){const q=n.get(s.n)||0;if(!q&&dem.dep!==no.N)continue;const R=[...s.r].filter(x=>x[1]>0),m=somme(R,x=>x[1]),li=ligne(s.n,'Sachet '+s.n,pl(q,'pièce')+(dem.dep===no.N?m?', il en manque '+m:', complet':''));if(m&&dem.dep===no.N){manque+=m;const d=el('details');d.append(el('summary','','Voir ce qui manque'),...R.map(([i,q])=>el('div','',q+'× '+set.pieces[i].slice(1,4).join(' '))));li.append(d)}}if(n.get(0))ligne('+','À part',pl(n.get(0),'pièce')+' en plus')}
 else for(const s of parties)if(n.get(s.n))ligne(s.n,s.nom,pl(n.get(s.n),'pièce'));
 const go=bouton('Fermer',()=>f.fermer(),'rg');a.append(go,bouton('Retour',recule),bouton('Recommencer un démontage',()=>accueilDem(true)));
 c.replaceChildren(el('h3','jouer-t','Bravo, tout est démonté !'),el('p','jouer-g',pl(L.total,'pièce')+' retirée'+(L.total>1?'s':'')+' et rangée'+(L.total>1?'s':'')+'. '+(mode===2?'Pour reconstruire, ouvrez les sacs dans l\'ordre, en commençant par le sac 1.':manque?'Les pièces qui manquent font partie du set mais ne servaient pas dans ce modèle.':'')),ul,a);c.scrollTop=0;go.focus({preventScroll:true})}
document.addEventListener('keydown',e=>{if(dem?.ecran!=='pas'||document.querySelector('dialog[open]:not(#jouer-dem)')||e.repeat||e.altKey||e.ctrlKey||e.metaKey)return;if(e.key==='ArrowRight'){e.preventDefault();avance()}if(e.key==='ArrowLeft'){e.preventDefault();recule()}});
N3D.outil({id:'demonter',quand:'apres',nom:'Démonter',texte:'Défaire le modèle étape par étape et ranger les pièces.',icone:'<path d="M5 27h22v-9H5zM9 18v-3h5v3M18 18v-3h5v3M16 11V2M12 6l4-4 4 4"/>',si:()=>!!notice()?.pret3d,action:demonter});

/* ======== branchements ======== */
N3D.sur('ouvrir',no=>{if(no?.type!=='notice'){if(vuA)compter(false);return}etapeVue=null;ouvreTemps(no);ouvreJeu(no)});
N3D.sur('fermer',()=>{for(const i of ['jouer-dem','jouer-eq','jouer-tps'])if($(i)?.open)$(i).close();if(vuA)compter(false);cumul=0;tId='';tMem?.oublier(afficheTemps);cacheBande();$('reste').textContent=''});
N3D.sur('etape',e=>{etapeVue=e;const no=notice();if(!no)return;if(tId!==no.id)ouvreTemps(no);if(eId!==no.id)ouvreJeu(no);afficheTemps();voirJeu();if(dem?.ecran==='pas')montre3d(dem.L[dem.k].n,false)});
N3D.sur('fait',({n,faite})=>{const no=notice();if(!no)return;if(faite)noteTemps(n);if(eMem&&eId===no.id)noteJeu(n,faite)});
N3D.sur('recommencer',()=>{const no=notice();if(!no)return;if(tMem&&tId===no.id&&Object.keys(tMem.r).length){const v=Math.round(vitesse(no)*1000);tMem.vider();tMem.mettre('v',v)}cumul=0;aff=0;if(vuA)vuA=maintenant();if(eMem&&eId===no.id)zeroJeu()});
}

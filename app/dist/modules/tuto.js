{ // Premier lancement : on apprend en construisant un vrai petit modèle, puis on choisit la suite
const {$,el}=N3D,TA=window.__TAURI__;if(TA&&!window.N3D_INVITE){
const S=el('style'),B=(t,f,c)=>{const b=el('button',c,t);b.type='button';b.onclick=f;return b},dors=t=>new Promise(r=>setTimeout(r,t));
S.textContent=`
#tuto{width:min(640px,calc(100vw - 24px));padding:0;overflow:auto}#tuto .c{padding:28px;display:grid;gap:16px}#tuto h2{font-size:32px}#tuto p{margin:0;font-size:18px;max-width:52ch}#tuto .d{background:var(--sc);display:block;width:100%;height:auto}#tuto .act{display:flex;flex-wrap:wrap;gap:10px}#tuto .act button{min-height:52px;font-size:17px}#tuto .q{display:grid;gap:10px}#tuto .q button{text-align:left;padding:16px 18px;font-weight:400}#tuto .q b{display:block;font-size:19px;line-height:1.25}#tuto .q small{color:var(--mut);font-size:15px}
#guide3{position:fixed;z-index:20;left:50%;top:84px;transform:translateX(-50%);width:min(430px,calc(100vw - 24px));background:var(--bg);color:var(--ink);border:3px solid var(--ok);border-radius:14px;padding:14px 16px;display:grid;gap:8px;box-shadow:0 6px 24px #0004}#guide3 b{font:700 21px/1.2 "Red Hat Display",system-ui,sans-serif}#guide3 p{margin:0}#guide3 .b{display:flex;justify-content:space-between;align-items:center;gap:10px}#guide3 small{color:var(--mut)}#guide3.ok{background:color-mix(in srgb,var(--ok) 14%,var(--bg))}
@media(min-width:821px){#guide3{left:auto;right:346px;transform:none;width:360px}}
:root.tel #guide3{top:auto;right:auto;left:50%;transform:translateX(-50%);bottom:calc(env(safe-area-inset-bottom,0px) + 190px)}
.tuto-la{outline:5px solid var(--ok)!important;outline-offset:3px;border-radius:10px}
`;document.head.append(S);
const phare='<svg class="d" viewBox="0 0 640 230" role="img" aria-label="Un petit phare en briques, une brique arrive par le haut"><g stroke="#1b1f22" stroke-width="2.500" stroke-linejoin="round"><path d="M190 196h260v18H190z" fill="#1f6fd0"/><path d="M250 178h140v18H250z" fill="#d9c79a"/><path d="M280 142h80v36h-80z" fill="#fff"/><path d="M280 106h80v36h-80z" fill="#c9282d"/><path d="M280 70h80v36h-80z" fill="#fff"/><path d="M290 18h60v32h-60z" fill="#f3c300"/><g fill="#1f6fd0"><path d="M206 188h22v8h-22zM412 188h22v8h-22z"/></g><path d="M288 63h20v7h-20zM332 63h20v7h-20z" fill="#fff"/></g><path d="M400 24v36M390 50l10 12 10-12" fill="none" stroke="#1b1f22" stroke-width="5" stroke-linecap="round" stroke-linejoin="round"/></svg>';
let dlg=null,carte=null,ici=null,n=0,marche=false;
const fen=(...x)=>{if(!dlg){dlg=el('dialog');dlg.id='tuto';dlg.addEventListener('cancel',()=>N3D.regler('tuto',1));document.body.append(dlg)}dlg.replaceChildren(...x);if(!dlg.open)dlg.showModal();return dlg},corps=(...x)=>{const c=el('div','c');c.append(...x);return c},act=(...x)=>{const d=el('div','act');d.append(...x);return d},dessin=()=>{const t=el('div');t.innerHTML=phare;return t.firstChild};
const fermer=()=>{N3D.regler('tuto',1);dlg?.close()};
function bienvenue(){const m=el('p');m.setAttribute('role','status');const go=B('Commencer',async()=>{go.disabled=true;m.textContent='Un instant…';try{await construire()}catch(e){console.warn('tuto',e);m.textContent='Le modèle d\'essai ne s\'ouvre pas. Vous pouvez continuer sans lui.';go.disabled=false}},'rg');
 fen(dessin(),corps(el('h2','','Bienvenue'),el('p','','Ici, vos notices de briques sont en 3D : vous tournez le modèle, et chaque pièce montre où elle se pose.'),el('p','','On essaie ensemble avec un petit phare. Cela prend une minute.'),m,act(go,B('Passer',()=>suite()))))}
const trouver=()=>N3D.catalogue().find(c=>c.nom==='Petit phare');
async function construire(){if(!trouver()){$('ex').click();for(let i=0;i<80&&!trouver();i++)await dors(250)}const c=trouver();if(!c)throw 0;N3D.regler('guide',1);await dors(200);fermer();await N3D.ouvrir(c.id);for(let i=0;i<80&&!N3D.notice()?.pret3d;i++)await dors(150);if(N3D.etat().cur!==1)N3D.aller(1);n=0;marche=true;pas()}
/* les gestes : chacun se valide quand la personne l'a vraiment fait */
const bouge=()=>{let q=null;const a=e=>q=[e.clientX,e.clientY],b=e=>{if(q&&Math.hypot(e.clientX-q[0],e.clientY-q[1])>40)bien()},c=()=>q=null,v=$('vue');v.addEventListener('pointerdown',a,true);v.addEventListener('pointermove',b,true);addEventListener('pointerup',c,true);return()=>{v.removeEventListener('pointerdown',a,true);v.removeEventListener('pointermove',b,true);removeEventListener('pointerup',c,true)}};
const quand=f=>{const t=setInterval(()=>f()&&bien(),200);return()=>clearInterval(t)};
const G=[
 ['Faites tourner le modèle','Appuyez sur l\'image et glissez, avec la souris ou le doigt.',()=>null,bouge],
 ['Touchez une pièce','Elle se lève et montre ce qu\'il y a dessous.',()=>null,()=>quand(()=>!$('bul').hidden&&!$('bp').hidden)],
 ['Revoyez comment elle se pose','Glissez le petit rond de gauche à droite.',()=>$('an'),()=>{const f=()=>bien();$('anr').addEventListener('input',f);return()=>$('anr').removeEventListener('input',f)},()=>!$('an').hidden],
 ['Voici les pièces à prendre','Touchez une image pour voir la pièce en grand et connaître son nom.',()=>$('pieces'),null],
 ['Étape suivante','La pièce est posée en vrai ? Appuyez sur le bouton rouge.',()=>$('fait'),()=>{const d=N3D.etat().cur;return quand(()=>N3D.etat().cur!==d)}]];
let arret=null;
function propre(){arret?.();arret=null;ici?.classList.remove('tuto-la');ici=null}
function bien(){if(!marche||!carte||carte.classList.contains('ok'))return;propre();carte.classList.add('ok');carte.firstChild.textContent='Bravo !';setTimeout(()=>{n++;pas()},900)}
function pas(){propre();if(!marche)return;const g=G[n];if(!g)return finir();if(g[4]&&!g[4]()){n++;return pas()}
 if(!carte){carte=el('div');carte.id='guide3';carte.setAttribute('role','status');document.body.append(carte)}carte.className='';const b=el('div','b');b.append(el('small','',(n+1)+' sur '+G.length),B(g[3]?'Passer':'J\'ai compris',()=>{n++;pas()},g[3]?'':'rg'));carte.replaceChildren(el('b','',g[0]),el('p','',g[1]),b);
 ici=g[2]();ici?.classList.add('tuto-la');arret=g[3]?.()||null}
function finir(){marche=false;propre();carte?.remove();carte=null;$('ret').click();setTimeout(suite,350)}
function suite(){N3D.regler('tuto',1);const q=el('div','q'),o=(t,x,f)=>{const b=B('',()=>{dlg.close();f()});b.append(el('b','',t),el('small','',x));q.append(b)};
 o('Une notice papier, en PDF','Une IA la transforme en 3D. On vous aide à la brancher, pas à pas.',()=>N3D.monIA?.());o('Un fichier .notice, Studio ou LDraw','Il s\'ouvre tout de suite, sans IA et sans Internet.',()=>$('aj').click());o('Rien pour l\'instant','Le petit phare reste dans vos notices. Vous pouvez le finir.',()=>{});
 fen(corps(el('h2','','Et vous, qu\'avez-vous ?'),q,el('p','','Pour revoir ce tutoriel : bouton « Tutoriel », en bas de la page d\'accueil.')))}
N3D.sur('fermer',()=>{if(marche&&G[n]){marche=false;propre();carte?.remove();carte=null}});
N3D.tuto=bienvenue;$('qp').before(B('Tutoriel',bienvenue),' ');$('ex').before(B('Suivre le tutoriel',bienvenue,'rg'),' ');
// une seule fois, et seulement pour une bibliothèque encore vide
N3D.appel('etat').then(async e=>{await dors(400);if(!(e.ajoutees||[]).length&&!N3D.regle('tuto')&&$('atelier').hidden&&!document.querySelector('dialog[open]'))bienvenue()},()=>{});
}}

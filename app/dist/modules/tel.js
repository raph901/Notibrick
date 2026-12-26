{ // Téléphone : le modèle prend tout l'écran, les commandes flottent autour
const {$,el}=N3D,R=document.documentElement,mq=matchMedia('(max-width:820px),(max-height:520px)'),S=el('style');
S.textContent=`
:root.tel #atelier{position:fixed;inset:0;height:auto;grid-template:auto auto auto minmax(0,1fr) auto/minmax(0,1fr);background:var(--sc);touch-action:manipulation;user-select:none;-webkit-user-select:none}
:root.tel #atelier main{display:contents}:root.tel #scene{grid-area:1/1/-1/-1;min-height:0}
:root.tel #atelier>header,:root.tel #atelier>#bandeau,:root.tel #atelier aside,:root.tel #atelier>footer{z-index:3;background:none;border:0;pointer-events:none}
:root.tel #atelier>header>*,:root.tel #bandeau>*,:root.tel #pieces>*,:root.tel footer>*{pointer-events:auto}
/* en haut : retour, numéro de l'étape, outils */
:root.tel #atelier>header{grid-area:1/1;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:calc(env(safe-area-inset-top,0px) + 10px) 10px 4px}
:root.tel #ret,:root.tel #bo{width:44px;height:44px;min-height:0;padding:0;border-radius:50%;border:0;font-size:0;display:flex;align-items:center;justify-content:center;gap:0;box-shadow:0 1px 5px #0003;flex:none}:root.tel #bl{display:none}
:root.tel #bo::before{content:"";width:5px;height:5px;border-radius:50%;background:currentColor;box-shadow:-8px 0 0 currentColor,8px 0 0 currentColor}
:root.tel #atelier>header>div:nth-child(2){position:static;flex:0 1 auto;min-width:0;cursor:pointer}:root.tel #txt{display:block;font-size:15px;background:var(--bg);border-radius:22px;padding:0 16px;line-height:40px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;box-shadow:0 1px 5px #0003}:root.tel.tel-faite #txt::after{content:" ✓";color:var(--ok)}:root.tel #reste{display:none}
:root.tel #jauge{position:absolute;left:0;right:0;top:0;height:4px;margin:0;border-radius:0;background:#0002}
/* les pièces : une image et un nombre */
:root.tel #atelier aside{grid-area:3/1;padding:4px 10px 0;overflow:visible}:root.tel #pieces{display:flex;gap:6px;overflow-x:auto;padding:0 0 6px;scrollbar-width:none;pointer-events:none}:root.tel #pieces::-webkit-scrollbar{display:none}
:root.tel #pieces .p{position:relative;display:block;width:58px;height:58px;min-height:0;padding:0;border:0;background:none;border-radius:12px;flex:none;overflow:hidden;font-size:0;box-shadow:0 1px 5px #0003}:root.tel #pieces .p .i{display:block;width:58px;height:58px;border-radius:12px}
:root.tel #pieces .p>span:nth-child(2){position:absolute;right:0;bottom:0;background:var(--bg);border-radius:9px 0 0 0;padding:0 3px 0 6px;height:21px;overflow:hidden;white-space:nowrap;line-height:0}:root.tel #pieces .p b{font-size:14px;line-height:20px}:root.tel #pieces .p small,:root.tel #pieces .p br{display:none}
:root.tel #pieces>span,:root.tel #pieces .no2{display:none}:root.tel #pieces .fx{order:-1;align-self:center;background:var(--bg);border-width:1px;padding:6px 10px;font-size:13px;line-height:1.2;max-width:170px}
/* couleurs qui se ressemblent : petit, à la fin de la rangée */
:root.tel #pieces .voir-at{order:9;flex:none;height:58px;width:236px;background:var(--bg);border:0;border-radius:12px;padding:5px 10px;font-size:12px;line-height:1.2;display:flex!important;flex-wrap:wrap;gap:2px 12px;align-content:center;box-shadow:0 1px 5px #0003}:root.tel #pieces .voir-at span{font-size:12px;font-weight:600;margin:0}:root.tel #pieces .voir-at .voir-pa{width:18px;height:18px;border-radius:5px;margin-right:5px;font-size:9px}
/* au milieu : seulement ce qui change de l'habitude (petit montage, module) */
:root.tel .lab{top:var(--lab,130px);left:10px;background:none;padding:0;pointer-events:none}:root.tel .lab>*{pointer-events:auto}:root.tel #vue .lab h2,:root.tel .faite{display:none}:root.tel #sous{display:none}:root.tel.tel-sous #sous{display:inline-block;background:var(--bg);color:var(--ink);border-radius:14px;padding:3px 11px;font-size:13px;font-weight:600}
:root.tel #ph{gap:5px;margin-top:6px}:root.tel #ph button{min-width:36px;min-height:36px;padding:0 9px;font-size:15px;border-radius:18px}:root.tel #ph i{height:18px}
/* en bas : reculer, avancer */
:root.tel #atelier>footer{grid-area:5/1;display:flex;justify-content:space-between;align-items:flex-end;padding:0 14px calc(env(safe-area-inset-bottom,0px) + 14px);height:0;overflow:visible}
:root.tel #prec,:root.tel #fait{width:64px;height:64px;min-height:0;border-radius:50%;padding:0;font-size:0;display:flex;align-items:center;justify-content:center;gap:0;box-shadow:0 2px 8px #0004;flex:none}:root.tel #prec{border:0}
:root.tel #prec::before,:root.tel #fait::before{content:"";width:15px;height:15px;border:solid currentColor;border-width:4px 4px 0 0;transform:translateX(-3px) rotate(45deg)}:root.tel #prec::before{transform:translateX(3px) rotate(-135deg)}:root.tel #prec:disabled{visibility:hidden}
:root.tel.tel-texte #fait{width:auto;max-width:calc(100vw - 110px);height:auto;min-height:56px;border-radius:28px;padding:8px 22px;font-size:16px;line-height:1.2;margin-left:auto}:root.tel.tel-texte #fait::before{content:none}
:root.tel .out{left:10px;right:10px;bottom:calc(env(safe-area-inset-bottom,0px) + 18px);justify-content:center;pointer-events:none;gap:8px}:root.tel .out>*{pointer-events:auto}
:root.tel #bul:has(#bp[hidden]){display:none}:root.tel #bul:not([hidden]),:root.tel #an:not([hidden]){margin:0;border-radius:14px;box-shadow:0 1px 5px #0003;font-size:14px}:root.tel #bul:not([hidden])~#an{margin-top:0}:root.tel #bul button{min-height:40px;padding:4px 10px}
:root.tel #an{padding-top:4px;padding-bottom:4px}:root.tel #an label{gap:0;font-size:13px}
:root.tel #an:not([hidden]),:root.tel #bul:not([hidden]):has(#bp:not([hidden])):has(+#an[hidden]){margin-bottom:14px}
:root.tel #rc,:root.tel #rj{width:44px;height:44px;min-height:0;padding:0;border-radius:50%;border:0;font-size:0;display:flex;align-items:center;justify-content:center;gap:0;box-shadow:0 1px 5px #0003;order:9}:root.tel #pr{display:none}:root.tel:not(.tel-bouge) #rc{display:none}:root.tel.tel-texte #rc,:root.tel.tel-texte #rj{display:none}
:root.tel #rc svg,:root.tel #rj svg{width:22px;height:22px;fill:none;stroke:currentColor;stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round}:root.tel #nt{order:8}:root:not(.tel) #rc svg,:root:not(.tel) #rj svg{display:none}
:root.tel.tel-texte .out{bottom:calc(env(safe-area-inset-bottom,0px) + 80px)}
/* salle : une seule ligne */
:root.tel #atelier>#bandeau{grid-area:2/1;padding:4px 10px 2px;pointer-events:none}:root.tel .sal-b{flex-wrap:nowrap;gap:8px;background:var(--bg);border-radius:20px;padding:4px 6px;box-shadow:0 1px 5px #0003}:root.tel .sal-b .m1{flex:1 1 auto;gap:8px}:root.tel .sal-b .sal-av{width:30px;height:30px}:root.tel .sal-b b{font-size:13px;line-height:1.15;display:-webkit-box;-webkit-line-clamp:2;-webkit-box-orient:vertical;overflow:hidden}:root.tel .sal-b .au{font-size:13px;line-height:1.2}:root.tel .sal-b small{display:none}:root.tel .sal-b .au{flex:none;gap:4px}:root.tel .sal-b button{min-height:34px;padding:2px 11px;font-size:13px;border-radius:17px;flex:none;min-width:max-content}
:root.tel #atelier:has(#scene.cmp) aside{display:none}:root.tel #scene.cmp{padding-top:60px}:root.tel #scene.cmp #tot{display:none}:root.tel #scene.cmp .lab{top:8px}:root.tel #scene.cmp .lab h2{display:block;background:var(--bg);border-radius:14px;padding:3px 11px;font-size:14px}
`;document.head.append(S);
const ico=(b,d,t)=>{b.setAttribute('aria-label',t);b.insertAdjacentHTML('beforeend','<svg viewBox="0 0 24 24" aria-hidden="true">'+d+'</svg>')};
ico($('rc'),'<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/><circle cx="12" cy="12" r="2.4"/>','Recentrer');ico($('rj'),'<path d="M5 12a7 7 0 1 0 2.2-5.1L4 10M4 5v5h5"/>','Rejouer');
const A=$('atelier'),tete=A.querySelector('header'),num=tete.children[1],cl=(c,v)=>R.classList.toggle(c,!!v);
num.setAttribute('role','button');num.tabIndex=0;num.addEventListener('click',()=>mq.matches&&$('bl').click());num.addEventListener('keydown',e=>{if(mq.matches&&(e.key==='Enter'||e.key===' ')){e.preventDefault();$('bl').click()}});
/* le repère du petit montage se place juste sous les pièces */
const place=()=>{if(!mq.matches||A.hidden)return;const y=$('pieces').offsetParent?$('pieces').getBoundingClientRect().bottom:0,h=Math.max(y,tete.getBoundingClientRect().bottom,$('bandeau').hidden?0:$('bandeau').getBoundingClientRect().bottom);$('scene').style.setProperty('--lab',Math.round(h+4)+'px')},ro=new ResizeObserver(place);[A,$('pieces'),$('bandeau'),tete].forEach(x=>ro.observe(x));
const etat=()=>{cl('tel',mq.matches);const t=$('sous').textContent;cl('tel-faite',!$('faite').hidden);cl('tel-sous',!$('ph').hidden||/On pose|fois|à part/.test(t));cl('tel-texte',!/^(C'est fait(, étape suivante)?|Suite.*|Étape suivante|Continuer)$/.test($('fait').textContent.trim()));$('fait').setAttribute('aria-label',$('fait').textContent);place()};
new MutationObserver(etat).observe($('fait'),{childList:true,characterData:true,subtree:true});new MutationObserver(etat).observe($('sous'),{childList:true,characterData:true,subtree:true});mq.addEventListener('change',etat);N3D.sur('etape',etat);N3D.sur('ouvrir',()=>{cl('tel-bouge',false);etat()});etat();
/* « Recentrer » seulement quand la vue a bougé */
let q=null;$('vue').addEventListener('pointerdown',e=>q=[e.clientX,e.clientY],true);$('vue').addEventListener('pointermove',e=>{if(q&&Math.hypot(e.clientX-q[0],e.clientY-q[1])>8&&e.target.tagName==='CANVAS')cl('tel-bouge',true)},true);addEventListener('pointerup',()=>q=null,true);$('rc').addEventListener('click',()=>cl('tel-bouge',false));
/* plein écran du navigateur : enlève la barre d'adresse quand le téléphone le permet */
const peut=()=>!!R.requestFullscreen&&!window.__TAURI__,plein=()=>R.requestFullscreen({navigationUI:'hide'}).catch(()=>{});let fait=false;
A.addEventListener('click',()=>{if(fait||!mq.matches||!window.N3D_INVITE||!peut()||document.fullscreenElement)return;fait=true;plein()},true);
N3D.outil({id:'plein',quand:'app',nom:'Plein écran',texte:'Cacher la barre du navigateur, ou la remettre.',icone:'<path d="M5 12V5h7M27 12V5h-7M5 20v7h7M27 20v7h-7"/>',si:()=>peut()&&mq.matches,action:()=>document.fullscreenElement?document.exitFullscreen():plein()});
N3D.outil({id:'pasfini',quand:'pendant',nom:'Étape pas finie',texte:'Enlever la coche de cette étape.',icone:'<circle cx="16" cy="16" r="11"/><path d="M12 12l8 8M20 12l-8 8"/>',si:()=>mq.matches&&!$('faite').hidden&&!N3D.mene,action:()=>$('dec').click()});
}

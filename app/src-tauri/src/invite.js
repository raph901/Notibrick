// Page ouverte par un invité : remplace les commandes de l'application par la salle de l'hôte.
(function(){var fait=false;function dire(m){var d=document.getElementById('n3dc');if(!d||fait)return;fait=true;d.innerHTML='';var p=document.createElement('p');p.textContent=m;d.appendChild(p);var b=document.createElement('button');b.textContent='Réessayer';b.onclick=function(){location.reload()};d.appendChild(b)}
window.N3D_PANNE=dire;window.addEventListener('error',function(e){dire(e.target&&e.target.tagName==='SCRIPT'?'La connexion est trop faible. Rapprochez-vous du Wi-Fi, puis réessayez.':'Ce navigateur est trop ancien. Mettez à jour le téléphone, ou ouvrez la page avec Chrome ou Safari à jour.')},true);
setTimeout(function(){if(!window.N3D_PRET)dire('La page met trop de temps à arriver. Vérifiez le Wi-Fi, puis réessayez.')},45000);
[Array,String].forEach(function(T){if(!T.prototype.at)Object.defineProperty(T.prototype,'at',{value:function(i){return this[i<0?this.length+i:i]}})});
if(!window.HTMLDialogElement||!HTMLDialogElement.prototype.showModal)dire('Ce navigateur est trop ancien. Mettez à jour le téléphone, ou ouvrez la page avec Chrome ou Safari à jour.')})();
(()=>{const CLE='notices3d',ecoute=[];let infos=null;
const lire=()=>{try{return JSON.parse(localStorage.getItem(CLE)||'{}')}catch(e){return{}}};
const api=(c,corps)=>fetch('/api/'+c,corps?{method:'POST',headers:{'X-N3D':'1','Content-Type':'application/json'},body:JSON.stringify(corps)}:{cache:'no-store'}).then(r=>{if(r.status===401)throw Object.assign(new Error('dehors'),{dehors:true});if(!r.ok)throw new Error('réseau');return r.json()});
window.N3D_INVITE={api,entrer(n){infos=n;return Promise.all(ecoute.map(f=>f()))},event:{listen:async(q,f)=>{ecoute.push(f)}},
core:{invoke:async(c,a)=>{if(c==='etat')return{ajoutees:infos?[infos]:[],progressions:lire()};if(c==='sauver'){const p=lire();p[a.id]=a.progression;try{localStorage.setItem(CLE,JSON.stringify(p))}catch(e){}return null}throw 'Cela se fait sur l\'appareil qui invite.'}}}})();

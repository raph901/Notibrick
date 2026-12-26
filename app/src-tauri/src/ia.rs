//! L'IA de la personne, avec sa clé : Claude, OpenAI, Gemini, une IA locale ou une adresse compatible. Plusieurs agents travaillent ensemble.
use crate::{atelier::*, consignes, donnees::Res};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, path::Path, sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed}, Arc, Mutex}, time::Duration};

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config { pub fournisseur: String, pub url: String, pub modele: String, pub agents: u32, pub limite: u64, #[serde(skip_serializing_if = "String::is_empty")] pub coffre: String }
impl Config {
    pub fn lire(racine: &Path) -> Self {
        let mut c: Self = std::fs::read(racine.join("ia.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        if c.agents == 0 { c.agents = 3 }
        if c.limite == 0 { c.limite = 3_000_000 }
        c.agents = c.agents.min(8);
        c
    }
    pub fn ecrire(&self, racine: &Path) -> Res<()> {
        let f = racine.join("ia.json");
        let non = |e: std::io::Error| format!("Le réglage n'est pas enregistré ({e}).");
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        // lisible par cette personne seulement, dès la création
        #[cfg(unix)] { use std::os::unix::fs::{OpenOptionsExt, PermissionsExt}; o.mode(0o600); if f.exists() { std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o600)).map_err(non)? } }
        std::io::Write::write_all(&mut o.open(&f).map_err(non)?, &serde_json::to_vec(self).unwrap_or_default()).map_err(non)?;
        Ok(())
    }
    pub fn base(&self) -> String {
        match self.fournisseur.as_str() { "claude" if self.url.starts_with("http://127.0.0.1:") => self.url.as_str(), "claude" => "https://api.anthropic.com/v1", "openai" => "https://api.openai.com/v1", "gemini" => "https://generativelanguage.googleapis.com/v1beta/openai", _ => self.url.trim().trim_end_matches('/') }.trim_end_matches("/chat/completions").to_string()
    }
    /// Une clé ne part jamais en clair sur Internet : http seulement vers cet ordinateur ou la maison.
    pub fn verifier(&self) -> Res<()> {
        let b = self.base();
        if !["claude", "openai", "gemini", "local", "autre"].contains(&self.fournisseur.as_str()) { return Err("Choisissez d'abord votre IA.".into()) }
        if b.contains(['@', ' ', '\\', '?', '#']) { return Err("Cette adresse n'est pas correcte.".into()) }
        if b.starts_with("https://") { return Ok(()) }
        let h = b.strip_prefix("http://").ok_or("L'adresse doit commencer par http:// ou https://.")?;
        let h = if let Some(x) = h.strip_prefix('[') { x.split(']').next().unwrap_or("") } else { h.split([':', '/']).next().unwrap_or("") };
        let chez_moi = h == "localhost" || h.ends_with(".local") || h.parse::<std::net::IpAddr>().is_ok_and(|i| match i { std::net::IpAddr::V4(i) => i.is_loopback() || i.is_private(), std::net::IpAddr::V6(i) => i.is_loopback() });
        if chez_moi { Ok(()) } else { Err("Cette adresse n'est pas protégée. Utilisez https://.".into()) }
    }
    pub fn mettre_cle(&mut self, cle: &str) -> Res<()> { self.coffre = if cle.trim().is_empty() { String::new() } else { coffre::fermer(cle.trim())? }; Ok(()) }
    fn cle(&self) -> String { coffre::ouvrir(&self.coffre).unwrap_or_default() }
}
/// La clé est chiffrée par Windows pour ce compte ; ailleurs, le fichier n'est lisible que par la personne.
mod coffre {
    use base64::{engine::general_purpose::STANDARD as B, Engine};
    #[cfg(windows)]
    fn dpapi(b: &[u8], fermer: bool) -> Option<Vec<u8>> {
        use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
        let e = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 };
        let mut s = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        unsafe {
            let n = std::ptr::null();
            let ok = if fermer { CryptProtectData(&e, n, n as _, n as _, n as _, CRYPTPROTECT_UI_FORBIDDEN, &mut s) } else { CryptUnprotectData(&e, std::ptr::null_mut(), n as _, n as _, n as _, CRYPTPROTECT_UI_FORBIDDEN, &mut s) };
            if ok == 0 || s.pbData.is_null() { return None }
            let v = std::slice::from_raw_parts(s.pbData, s.cbData as usize).to_vec();
            LocalFree(s.pbData as _);
            Some(v)
        }
    }
    #[cfg(not(windows))]
    fn dpapi(b: &[u8], _: bool) -> Option<Vec<u8>> { Some(b.to_vec()) }
    pub fn fermer(c: &str) -> Result<String, String> { dpapi(c.as_bytes(), true).map(|v| B.encode(v)).ok_or_else(|| "La clé n'a pas pu être protégée.".into()) }
    pub fn ouvrir(c: &str) -> Option<String> { String::from_utf8(dpapi(&B.decode(c).ok()?, false)?).ok() }
}

// ---------- conversation
pub struct Appel { pub id: String, pub nom: String, pub args: Value }
enum Tour { Moi(String, Vec<Vec<u8>>), Ia(Value), Outils(Vec<(String, String, bool, Vec<Vec<u8>>)>) }
/// Une panne : `fatale` arrête tout (clé refusée, plus de crédit…).
pub struct Panne { pub texte: String, pub fatale: bool }
struct Client { web: ureq::Agent, cfg: Config, cle: String }
fn b64(b: &[u8]) -> String { base64::engine::general_purpose::STANDARD.encode(b) }

impl Client {
    fn new(cfg: &Config) -> Res<Self> {
        cfg.verifier()?;
        let web = ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(20))).timeout_global(Some(Duration::from_secs(600))).build().into();
        let cle = cfg.cle();
        if cle.is_empty() && !matches!(cfg.fournisseur.as_str(), "local" | "autre") { return Err("Il manque votre clé.".into()) }
        Ok(Self { web, cle, cfg: cfg.clone() })
    }
    fn claude(&self) -> bool { self.cfg.fournisseur == "claude" }
    fn demander(&self, chemin: &str, corps: Option<&Value>) -> Result<Value, (u16, String, u64)> {
        let u = format!("{}{chemin}", self.cfg.base());
        let e = |e: ureq::Error| (0, format!("Pas de réponse de l'IA ({e})."), 0);
        let tetes: Vec<(&str, String)> = if self.claude() { vec![("x-api-key", self.cle.clone()), ("anthropic-version", "2023-06-01".into())] } else if self.cle.is_empty() { vec![] } else { vec![("authorization", format!("Bearer {}", self.cle))] };
        let mut r = match corps {
            Some(c) => { let mut q = self.web.post(&u).header("content-type", "application/json"); for (k, v) in &tetes { q = q.header(*k, v) } q.send(c.to_string()).map_err(e)? }
            None => { let mut q = self.web.get(&u); for (k, v) in &tetes { q = q.header(*k, v) } q.call().map_err(e)? }
        };
        let s = r.status().as_u16();
        let pause = r.headers().get("retry-after").and_then(|x| x.to_str().ok()?.parse().ok()).unwrap_or(0);
        let t = r.body_mut().with_config().limit(40 << 20).read_to_string().map_err(|x| (0, format!("Réponse coupée ({x})."), 0))?;
        let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
        if (200..300).contains(&s) && !v.is_null() { return Ok(v) }
        let v = if v.is_array() { v[0].clone() } else { v };
        let m = v["error"]["message"].as_str().or(v["message"].as_str()).or(v["error"].as_str()).unwrap_or("").chars().take(300).collect();
        Err((s, m, pause))
    }
    fn panne(&self, (s, m, _): (u16, String, u64)) -> Panne {
        let p = |t: &str, fatale| Panne { texte: if m.is_empty() { t.to_string() } else { format!("{t} ({m})") }, fatale };
        match s {
            0 => p(if self.cfg.fournisseur == "local" { "L'IA de votre ordinateur ne répond pas. Ouvrez LM Studio ou Ollama, puis chargez un modèle." } else { "L'IA ne répond pas. Vérifiez Internet." }, false),
            401 | 403 => p("L'IA refuse votre clé. Vérifiez-la dans « Mon IA ».", true),
            402 => p("Votre compte n'a plus de crédit chez ce fournisseur.", true),
            404 => p("Ce modèle ou cette adresse n'existe pas. Choisissez un autre modèle dans « Mon IA ».", true),
            429 if m.to_lowercase().contains("quota") || m.to_lowercase().contains("billing") => p("Votre compte n'a plus de crédit, ou sa limite est atteinte.", true),
            429 => p("Trop de demandes à la fois. Mettez moins d'agents, ou réessayez plus tard.", false),
            400 if m.to_lowercase().contains("credit") => p("Votre compte n'a plus de crédit chez ce fournisseur.", true),
            400 | 422 if m.to_lowercase().contains("image") || m.to_lowercase().contains("vision") => p("Ce modèle ne voit pas les images. Choisissez un modèle qui sait les lire.", true),
            400 | 422 => p("L'IA refuse la demande.", false),
            _ => p(&format!("L'IA a une panne (erreur {s})."), false),
        }
    }
    fn modeles(&self) -> Result<Vec<String>, Panne> {
        let v = self.demander(if self.claude() { "/models?limit=100" } else { "/models" }, None).map_err(|e| self.panne(e))?;
        let mut l: Vec<String> = v["data"].as_array().or(v["models"].as_array()).into_iter().flatten().filter_map(|m| m["id"].as_str().or(m["name"].as_str())).map(|s| s.trim_start_matches("models/").to_string())
            .filter(|n| !["embed", "whisper", "tts", "dall-e", "moderation", "transcribe", "realtime", "audio", "imagen", "veo", "-image", "sora", "babbage", "davinci", "aqa"].iter().any(|x| n.contains(x))).collect();
        l.dedup();
        Ok(l)
    }
    /// Envoie la conversation. Rend le message de l'IA (tel quel), son texte, ses appels d'outils et les jetons comptés.
    fn parler(&self, systeme: &str, conv: &[Tour], outils: &[(&str, &str, Value)], stop: &dyn Fn() -> bool) -> Result<(Value, String, Vec<Appel>, u64), Panne> {
        let corps = if self.claude() { self.corps_claude(systeme, conv, outils) } else { self.corps_ouvert(systeme, conv, outils) };
        let chemin = if self.claude() { "/messages" } else { "/chat/completions" };
        let mut essai = 0;
        let v = loop {
            match self.demander(chemin, Some(&corps)) {
                Ok(v) => break v,
                Err(e) => {
                    let (s, pause) = (e.0, e.2);
                    let p = self.panne(e);
                    if p.fatale || !(s == 0 || s == 408 || s == 409 || s == 429 || s >= 500) || essai >= 5 || stop() { return Err(p) }
                    let d = if pause > 0 { pause.min(90) } else { 2 << essai };
                    for _ in 0..d * 4 { if stop() { return Err(p) } std::thread::sleep(Duration::from_millis(250)) }
                    essai += 1
                }
            }
        };
        let n = |x: &Value| x.as_u64().unwrap_or(0);
        if self.claude() {
            let u = &v["usage"];
            let (mut t, mut a) = (String::new(), vec![]);
            for b in v["content"].as_array().into_iter().flatten() {
                match b["type"].as_str() { Some("text") => t += b["text"].as_str().unwrap_or(""), Some("tool_use") => a.push(Appel { id: b["id"].as_str().unwrap_or("").into(), nom: b["name"].as_str().unwrap_or("").into(), args: b["input"].clone() }), _ => {} }
            }
            if v["stop_reason"] == "refusal" { return Err(Panne { texte: "L'IA a refusé de continuer.".into(), fatale: false }) }
            Ok((v["content"].clone(), t, a, n(&u["input_tokens"]) + n(&u["cache_creation_input_tokens"]) + n(&u["cache_read_input_tokens"]) + n(&u["output_tokens"])))
        } else {
            let m = &v["choices"][0]["message"];
            if m.is_null() { return Err(Panne { texte: "L'IA a répondu vide.".into(), fatale: false }) }
            let mut m = m.clone();
            // certains serveurs locaux oublient l'identifiant
            if let Some(l) = m["tool_calls"].as_array_mut() { for (i, c) in l.iter_mut().enumerate() { if c["id"].as_str().unwrap_or("").is_empty() { c["id"] = format!("a{i}").into() } } }
            let a = m["tool_calls"].as_array().into_iter().flatten().map(|c| Appel { id: c["id"].as_str().unwrap_or("").into(), nom: c["function"]["name"].as_str().unwrap_or("").into(), args: match &c["function"]["arguments"] { Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null), v => v.clone() } }).collect();
            let u = &v["usage"];
            let k = n(&u["total_tokens"]).max(n(&u["prompt_tokens"]) + n(&u["completion_tokens"]));
            let t = m["content"].as_str().unwrap_or("").to_string();
            Ok((m, t, a, k))
        }
    }
    fn corps_claude(&self, systeme: &str, conv: &[Tour], outils: &[(&str, &str, Value)]) -> Value {
        let im = |b: &Vec<u8>| json!({ "type": "image", "source": { "type": "base64", "media_type": "image/jpeg", "data": b64(b) } });
        let mut ms: Vec<Value> = conv.iter().map(|t| match t {
            Tour::Moi(t, i) => { let mut c = vec![json!({ "type": "text", "text": t })]; c.extend(i.iter().map(im)); json!({ "role": "user", "content": c }) }
            Tour::Ia(v) => json!({ "role": "assistant", "content": v }),
            Tour::Outils(l) => json!({ "role": "user", "content": l.iter().map(|(id, t, e, i)| { let mut c = vec![json!({ "type": "text", "text": t })]; c.extend(i.iter().map(im)); json!({ "type": "tool_result", "tool_use_id": id, "is_error": e, "content": c }) }).collect::<Vec<_>>() }),
        }).collect();
        // la partie déjà lue coûte moins cher
        if let Some(b) = ms.last_mut().and_then(|m| m["content"].as_array_mut()).and_then(|c| c.last_mut()) { b["cache_control"] = json!({ "type": "ephemeral" }) }
        json!({ "model": self.cfg.modele, "max_tokens": 16000, "system": [{ "type": "text", "text": systeme, "cache_control": { "type": "ephemeral" } }], "messages": ms,
            "tools": outils.iter().map(|(n, d, p)| json!({ "name": n, "description": d, "input_schema": p })).collect::<Vec<_>>() })
    }
    fn corps_ouvert(&self, systeme: &str, conv: &[Tour], outils: &[(&str, &str, Value)]) -> Value {
        let im = |b: &Vec<u8>| json!({ "type": "image_url", "image_url": { "url": format!("data:image/jpeg;base64,{}", b64(b)) } });
        let mut ms = vec![json!({ "role": "system", "content": systeme })];
        for t in conv { match t {
            Tour::Moi(t, i) => { let mut c = vec![json!({ "type": "text", "text": t })]; c.extend(i.iter().map(im)); ms.push(json!({ "role": "user", "content": c })) }
            Tour::Ia(v) => ms.push(v.clone()),
            Tour::Outils(l) => {
                for (id, t, _, _) in l { ms.push(json!({ "role": "tool", "tool_call_id": id, "content": t })) }
                // les images d'un outil passent dans un message à part
                let i: Vec<Value> = l.iter().flat_map(|x| x.3.iter().map(im)).collect();
                if !i.is_empty() { let mut c = vec![json!({ "type": "text", "text": "Images rendues par les outils, dans l'ordre des appels :" })]; c.extend(i); ms.push(json!({ "role": "user", "content": c })) }
            }
        } }
        json!({ "model": self.cfg.modele, "messages": ms, "tools": outils.iter().map(|(n, d, p)| json!({ "type": "function", "function": { "name": n, "description": d, "parameters": p } })).collect::<Vec<_>>() })
    }
}
pub fn modeles(c: &Config) -> Res<Vec<String>> { let l = Client::new(c)?.modeles().map_err(|p| p.texte)?; if l.is_empty() { Err("Aucun modèle trouvé. Chargez un modèle dans votre IA.".into()) } else { Ok(l) } }

// ---------- plusieurs agents
/// Un travail en cours, visible dans l'application.
#[derive(Default)]
pub struct Marche { pub stop: AtomicBool, pub fini: AtomicBool, pub jetons: AtomicU64, pub limite: u64, pub demandes: AtomicU64, pub agents: Mutex<Vec<(u32, String, String)>>, pub erreur: Mutex<String>, pub pannes: AtomicU32, pub suivant: AtomicU32 }
impl Marche {
    pub fn etat(&self) -> Value { json!({ "agents": verrou(&self.agents).iter().map(|a| json!([a.1, a.2])).collect::<Vec<_>>(), "jetons": self.jetons.load(Relaxed), "limite": self.limite, "arret": self.stop.load(Relaxed) }) }
    fn arrete(&self) -> bool { self.stop.load(Relaxed) }
    fn casser(&self, t: String) { let mut e = verrou(&self.erreur); if e.is_empty() { *e = t } self.stop.store(true, Relaxed) }
}
struct Equipe<'a> { a: &'a Atelier, c: Client, id: &'a str, m: &'a Marche, n: usize }
fn role(n: &str) -> (&'static str, &'static [&'static str], usize) {
    match n {
        "Chef" => (consignes::CHEF, &["voir_pages", "voir_page", "noter_plan"], 40),
        "Chercheur" => (consignes::CHERCHEUR, &["voir_page", "chercher_piece", "lister_couleurs", "noter_pieces", "lire_projet"], 60),
        "Lecteur" => (consignes::LECTEUR, &["voir_page", "chercher_piece", "lister_couleurs", "noter_pieces", "noter_etapes", "supprimer_etape", "page_sans_etape", "lire_projet"], 60),
        "Relecteur" => (consignes::RELECTEUR, &["voir_page", "chercher_piece", "lister_couleurs", "noter_pieces", "noter_etapes", "supprimer_etape", "page_sans_etape", "lire_projet", "verifier"], 60),
        "Second lecteur" => (consignes::CONTRE_LECTEUR, &["voir_page", "confirmer_page", "chercher_piece", "lister_couleurs", "noter_pieces", "noter_etapes", "supprimer_etape", "page_sans_etape", "lire_projet"], 60),
        "Expert" => (consignes::EXPERT, &["voir_page", "proposer", "choisir", "placer", "voir_etape", "valider", "noter_etapes", "noter_pieces", "chercher_piece", "lire_projet"], 40),
        "Vérificateur" => (consignes::INVENTAIRE, &["voir_page", "chercher_piece", "lister_couleurs", "noter_pieces", "lire_projet"], 40),
        "Monteur" => (consignes::MONTEUR, &["voir_page", "proposer", "choisir", "placer", "voir_etape", "valider", "noter_etapes", "noter_pieces", "chercher_piece"], 26),
        "Contrôleur final" => (consignes::FINAL, &["verifier", "voir_page", "voir_pages", "voir_etape", "juger", "lire_projet"], 40),
        _ => (consignes::CONTROLEUR, &["voir_page", "voir_etape", "juger"], 40),
    }
}
impl Equipe<'_> {
    fn projet(&self) -> Res<Projet> { self.a.lire(self.id) }
    fn noter(&self, f: &str) { let _ = self.a.modifier(self.id, |p| { if !p.fait.iter().any(|x| x == f) { p.fait.push(f.into()) } Ok(()) }); }
    /// Un agent : il parle à l'IA et utilise les outils jusqu'à finir sa part. Vrai s'il a fini.
    fn agent(&self, nom: &str, ou: &str, tache: String, images: Vec<Vec<u8>>, fin: &dyn Fn() -> bool) -> bool {
        let (consigne, permis, tours) = role(nom);
        let k = self.m.suivant.fetch_add(1, Relaxed);
        verrou(&self.m.agents).push((k, nom.into(), ou.into()));
        let ok = self.travailler(consigne, permis, tours, tache, images, fin, !matches!(nom, "Chef" | "Monteur" | "Expert" | "Contrôleur" | "Second lecteur"), &format!("{nom} {k}"));
        verrou(&self.m.agents).retain(|a| a.0 != k);
        ok
    }
    fn travailler(&self, consigne: &str, permis: &[&str], tours: usize, tache: String, images: Vec<Vec<u8>>, fin: &dyn Fn() -> bool, dit_fini: bool, moi: &str) -> bool {
        let sys = format!("{}\n{consigne}", consignes::COMMUN);
        let ou: Vec<_> = outils().into_iter().filter(|o| permis.contains(&o.0)).collect();
        let mut conv = vec![Tour::Moi(tache, images)];
        let mut relances = 0;
        for _ in 0..tours {
            if self.m.arrete() { return false }
            if self.m.jetons.load(Relaxed) >= self.m.limite { self.m.casser("La limite que vous avez fixée est atteinte. Augmentez-la dans « Mon IA », puis continuez.".into()); return false }
            let (brut, _texte, appels, j) = match self.c.parler(&sys, &conv, &ou, &|| self.m.arrete()) {
                Ok(r) => r,
                Err(p) => { if p.fatale || self.m.pannes.fetch_add(1, Relaxed) >= 3 { self.m.casser(p.texte) } return false }
            };
            self.m.pannes.store(0, Relaxed);
            self.m.demandes.fetch_add(1, Relaxed);
            self.m.jetons.fetch_add(j, Relaxed);
            if brut.is_array() && brut.as_array().is_some_and(|l| l.is_empty()) { return dit_fini || fin() }
            conv.push(Tour::Ia(brut));
            if appels.is_empty() {
                if dit_fini || fin() { return true }
                relances += 1;
                if relances > 2 { return false }
                conv.push(Tour::Moi("Ta part n'est pas finie. Continue avec les outils.".into(), vec![]));
                continue
            }
            let r = appels.iter().map(|x| {
                let r = if self.m.arrete() { Err("Arrêté par la personne.".into()) } else if !permis.contains(&x.nom.as_str()) { Err(format!("L'outil {} n'est pas pour ton rôle.", x.nom)) } else {
                    // chaque agent signe : l'application refuse qu'il contrôle son propre travail
                    let mut v = x.args.clone();
                    if let Some(o) = v.as_object_mut() { o.insert("agent".into(), moi.into()); o.remove("force"); }
                    self.a.outil(self.id, &x.nom, &v)
                };
                match r { Ok(r) => (x.id.clone(), r.texte, false, r.images), Err(e) => (x.id.clone(), e, true, vec![]) }
            }).collect();
            conv.push(Tour::Outils(r));
            if fin() { return true }
        }
        fin()
    }
    /// Donne chaque part à un agent libre.
    fn repartir<T: Sync>(&self, l: &[T], f: impl Fn(&T) + Sync) {
        let i = AtomicU32::new(0);
        std::thread::scope(|s| for _ in 0..self.n.min(l.len()) { s.spawn(|| loop { let k = i.fetch_add(1, Relaxed) as usize; if k >= l.len() || self.m.arrete() { break } f(&l[k]) }); })
    }
    fn tout(&self) -> Res<()> {
        let p = self.projet()?;
        if p.pages == 0 { return Err("Cette notice n'a pas de pages.".into()) }
        // 1. le plan
        if p.plan.is_empty() {
            self.agent("Chef", "lit toute la notice", format!("La notice « {} » a {} pages. Fais le plan.", p.nom, p.pages), vec![], &|| self.projet().is_ok_and(|p| !p.plan.is_empty()));
            if self.m.arrete() { return Ok(()) }
            if self.projet()?.plan.is_empty() { self.a.modifier(self.id, |p| { p.plan = vec![Plage { de: 1, a: p.pages, genre: "montage".into(), scene: "principal".into() }]; Ok(()) })? }
        }
        let p = self.projet()?;
        let parts = |genre: &str, k: u32, mot: &str| -> Vec<(u32, u32, String, String)> { p.plan.iter().filter(|x| x.genre == genre).flat_map(|x| (x.de..=x.a).step_by(k as usize).map(move |d| (d, (d + k - 1).min(x.a), x.scene.clone()))).map(|(d, a, s)| (d, a, s, format!("{mot}:{d}-{a}"))).filter(|x| !p.fait.contains(&x.3)).collect() };
        // 2. l'inventaire, puis 3. la lecture des étapes
        self.repartir(&parts("liste", consignes::PAR_LISTE, "liste"), |(d, a, _, f)| {
            // l'agent a fini quand il s'arrête de lui-même
            let ok = self.agent("Chercheur", &format!("pages {d} à {a}"), format!("Ta part : l'inventaire des pages {d} à {a}. Quand tout est noté, réponds « fini »."), vec![], &|| false);
            if !ok { return }
            // un autre agent relit la même page : référence, couleur, quantité, forme
            if self.agent("Vérificateur", &format!("inventaire, pages {d} à {a}"), format!("Ta part : l'inventaire des pages {d} à {a}. Quand tout est vérifié, réponds « fini »."), vec![], &|| false) || !self.m.arrete() { self.noter(f) }
        });
        if self.m.arrete() { return Ok(()) }
        self.repartir(&parts("montage", consignes::PAR_LECTURE, "lire"), |(d, a, s, f)| {
            let connues = self.projet().map(|p| p.pieces.iter().map(|k| format!("{} = {} {}", k.cle, k.nom, k.couleur)).collect::<Vec<_>>().join(" ; ")).unwrap_or_default();
            let scenes = p.scenes.iter().map(|s| format!("{} ({})", s.id, s.nom)).collect::<Vec<_>>().join(", ");
            let reste = |p: &Projet| (*d..=*a).any(|n| !p.etapes.iter().any(|e| e.page == n) && !p.fait.iter().any(|f| *f == format!("vide:{n}")));
            self.agent("Lecteur", &format!("pages {d} à {a}"), format!("Ta part : les étapes des pages {d} à {a}, scène prévue : {}. Scènes de la notice : {scenes}.\nPièces déjà notées : {connues}.\nQuand toutes les étapes de ces pages sont notées et vérifiées, réponds « fini ».", if s.is_empty() { "principal" } else { s }), vec![], &|| false);
            if !self.m.arrete() && self.projet().is_ok_and(|p| !reste(&p)) { self.noter(f) }
        });
        if self.m.arrete() { return Ok(()) }
        // un autre agent relit chaque page et donne ses propres comptes
        let p = self.projet()?;
        let a_confirmer: Vec<(u32, u32)> = p.tranches("montage", consignes::PAR_LECTURE).into_iter().map(|x| (x.0, x.1)).filter(|(d, a)| (*d..=*a).any(|n| !p.page_confirmee(n))).collect();
        self.repartir(&a_confirmer, |(d, a)| {
            let fini = || self.projet().is_ok_and(|p| (*d..=*a).all(|n| p.page_confirmee(n)));
            self.agent("Second lecteur", &format!("pages {d} à {a}"), format!("Ta part : les pages {d} à {a}, déjà notées par un autre agent. Confirme chaque page avec confirmer_page."), vec![], &fini);
            // un agent qui cale ne bloque pas la suite ; le bilan des pertes et le contrôle passent encore après
            if !self.m.arrete() { let _ = self.a.modifier(self.id, |p| { for n in *d..=*a { if !p.page_confirmee(n) { p.fait.push(format!("lu2:{n}")); p.dire(format!("Page {n} : seconde lecture incomplète.")) } } Ok(()) }); }
        });
        if self.m.arrete() { return Ok(()) }
        // 4. les pertes : quantités, numéros d'étape, pages oubliées ; deux enquêtes au plus
        for f in ["bilan:1", "bilan:2"] {
            let p = self.projet()?;
            if p.est_fait(f) { continue }
            let l = self.a.pertes(&p);
            if l.is_empty() || self.m.arrete() { break }
            self.agent("Relecteur", "cherche ce qui manque", format!("Points à éclaircir :\n- {}\nQuand c'est fait, réponds « fini ».", l.iter().take(60).cloned().collect::<Vec<_>>().join("\n- ")), vec![], &|| false);
            if !self.m.arrete() { self.noter(f) }
        }
        if self.m.arrete() { return Ok(()) }
        // 5. montage : une scène par agent, les sous-ensembles d'abord ; 6. contrôle
        let ordre = self.projet()?.scenes_en_ordre();
        if ordre.is_empty() { return Err("Aucune étape n'a été trouvée sur ces pages. Essayez un modèle d'IA plus fort.".into()) }
        let etat: Mutex<HashMap<String, u8>> = Mutex::new(HashMap::new());
        std::thread::scope(|s| for _ in 0..self.n.min(ordre.len()) { s.spawn(|| loop {
            if self.m.arrete() { break }
            let p = match self.projet() { Ok(p) => p, Err(_) => break };
            let pris = { let mut e = verrou(&etat);
                if ordre.iter().all(|s| e.contains_key(s)) { break }
                let x = ordre.iter().find(|s| !e.contains_key(*s) && p.depend(s).iter().all(|d| !ordre.contains(d) || e.get(d) == Some(&2))).cloned();
                if let Some(s) = &x { e.insert(s.clone(), 1); }
                // jamais bloqué, même si deux scènes s'utilisent l'une l'autre
                else if !e.values().any(|v| *v == 1) { if let Some(s) = ordre.iter().find(|s| !e.contains_key(*s)) { e.insert(s.clone(), 1); drop(e); self.scene(s); verrou(&etat).insert(s.clone(), 2); continue } }
                x };
            match pris { Some(s) => { self.scene(&s); verrou(&etat).insert(s, 2); } None => std::thread::sleep(Duration::from_millis(300)) }
        }); });
        if self.m.arrete() { return Ok(()) }
        // 7. plusieurs regards sur le modèle fini, chacun sur une seule sorte de faute, puis les corrections
        let regard = |r: &(&str, &str, &str)| {
            let f = format!("final:{}", r.0);
            if self.projet().is_ok_and(|p| p.est_fait(&f)) { return }
            self.agent("Contrôleur final", r.1, format!("{}\nQuand c'est fait, réponds « fini ».", r.2), vec![], &|| false);
            if !self.m.arrete() { self.noter(&f) }
        };
        let (trois, dernier) = consignes::REGARDS.split_at(consignes::REGARDS.len() - 1);
        for l in [trois, dernier] {
            self.repartir(l, regard);
            for s in &ordre { if self.m.arrete() { return Ok(()) } self.scene(s) }
        }
        if self.m.arrete() { return Ok(()) }
        // 8. la notice
        self.a.terminer(self.id).map(|_| ())
    }
    /// Monte et contrôle par tronçons : une faute vue tôt n'est pas recopiée dans les étapes d'après.
    fn scene(&self, s: &str) {
        let Ok(p) = self.projet() else { return };
        let l: Vec<u32> = p.etapes.iter().filter(|e| e.scene == s).map(|e| e.n).collect();
        for k in (0..l.len()).step_by(consignes::PAR_MONTAGE) { self.troncon(s, &l[..(k + consignes::PAR_MONTAGE).min(l.len())], l.len()); if self.m.arrete() { return } }
    }
    fn troncon(&self, s: &str, l: &[u32], total: usize) {
        // deux avis par étape difficile, et jusqu'à REFUS_MAX corrections
        let tours = REFUS_MAX as usize * 2 + 3;
        for tour in 0..tours {
            let Ok(p) = self.projet() else { return };
            let nom = p.scenes.iter().find(|x| x.id == s).map_or(s.to_string(), |x| x.nom.clone());
            for (i, n) in l.iter().enumerate() {
                if self.m.arrete() { return }
                let Some(e) = self.projet().ok().and_then(|p| p.etape(*n).ok().cloned()) else { continue };
                if e.valide { continue }
                let pb = if e.poses.is_empty() { String::new() } else { e.doute };
                self.etape(*n, &format!("{nom}, étape {} sur {total}{}", i + 1, if pb.is_empty() { "" } else { ", correction" }), &pb);
            }
            let Ok(p) = self.projet() else { return };
            let a_lire: Vec<u32> = l.iter().copied().filter(|n| p.etape(*n).is_ok_and(|e| e.valide && !e.relue)).collect();
            if a_lire.is_empty() { return }
            let groupes: Vec<&[u32]> = a_lire.chunks(consignes::PAR_CONTROLE).collect();
            self.repartir(&groupes, |g| {
                let notes = p.etapes.iter().filter(|e| g.contains(&e.n) && !(e.doute.is_empty() && e.normal.is_empty())).map(|e| format!("{} : {}{}", e.n, e.doute, if e.normal.is_empty() { String::new() } else { format!(" (dit normal : {})", e.normal) })).collect::<Vec<_>>().join(" ; ");
                let numeros = g.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
                let avis = |p: &Projet, n: u32| p.etape(n).map_or(0, |e| e.juges.len());
                let fini = || self.projet().is_ok_and(|q| g.iter().all(|n| q.etape(*n).map_or(true, |e| e.relue || !e.valide || e.juges.len() > avis(&p, *n))));
                self.agent("Contrôleur", &format!("{nom}, {} étapes", g.len()), format!("Scène « {nom} ». Étapes à juger : {numeros}.{}", if notes.is_empty() { String::new() } else { format!(" Notes du monteur, à vérifier en premier : {notes}.") }), vec![], &fini);
            });
            // une étape jamais jugée malgré plusieurs contrôleurs ne bloque pas la fin, mais elle le dit
            if tour + 1 == tours && !self.m.arrete() { let _ = self.a.modifier(self.id, |p| { for e in p.etapes.iter_mut().filter(|e| l.contains(&e.n) && e.valide && !e.relue) { e.relue = true; if e.doute.is_empty() { e.doute = "Contrôle incomplet.".into() } } Ok(()) }); }
        }
    }
    /// Place les pièces d'une étape ; `demande` : ce que la personne veut corriger.
    fn etape(&self, n: u32, ou: &str, demande: &str) {
        let k = self.m.suivant.fetch_add(1, Relaxed);
        verrou(&self.m.agents).push((k, "Monteur".into(), format!("{ou}, calcul des places")));
        let r = if demande.is_empty() { self.a.outil(self.id, "proposer", &json!({ "etape": n })) } else { self.a.outil(self.id, "voir_etape", &json!({ "etape": n })) };
        verrou(&self.m.agents).retain(|a| a.0 != k);
        let (t, im) = match r { Ok(r) => (r.texte, r.images), Err(e) => (e, vec![]) };
        let Ok(p) = self.projet() else { return };
        let Ok(e) = p.etape(n) else { return };
        let l = e.pieces.iter().map(|c| { let k = p.pieces.iter().find(|k| k.cle == c.cle); format!("{}× {} « {} »", c.q, c.cle, k.map_or("?", |k| &k.nom)) }).chain(e.sous.iter().map(|c| format!("{}× sous-ensemble {}", c.q, c.cle))).collect::<Vec<_>>().join(", ");
        let q = if demande.is_empty() { String::new() } else { format!("\nCorrection demandée : « {demande} ». Corrige avec placer, vérifie avec voir_etape, puis valide.") };
        if !demande.is_empty() { let _ = self.a.modifier(self.id, |p| { if let Some(e) = p.etapes.iter_mut().find(|e| e.n == n) { e.valide = false; e.doute.clear() } Ok(()) }); }
        let qui = if e.refus >= 2 { "Expert" } else { "Monteur" };
        self.agent(qui, ou, format!("Étape {n}, page {}, zone {:?}, scène {}. À placer : {l}.{}{q}\n\n{t}", e.page, e.zone, e.scene, if e.note.is_empty() { String::new() } else { format!(" Note du lecteur : {}.", e.note) }), im, &|| self.projet().is_ok_and(|p| p.etape(n).is_ok_and(|e| e.valide)));
        // jamais bloqué : l'étape reste marquée « à relire »
        if !self.m.arrete() { let _ = self.a.modifier(self.id, |p| { if let Some(e) = p.etapes.iter_mut().find(|e| e.n == n && !e.valide) { e.valide = true; if e.doute.is_empty() { e.doute = if e.poses.is_empty() && !e.pieces.is_empty() { "Aucune place trouvée : pièces à poser d'après la page.".into() } else { "Place approchée.".into() } } e.choix.clear() } Ok(()) }); }
    }
}
/// Lance la conversion (ou la reprend). `corriger` : une étape et ce que la personne demande.
pub fn lancer(a: &Atelier, cfg: &Config, id: &str, m: &Marche, corriger: Option<(u32, String)>) {
    let r = Client::new(cfg).and_then(|c| {
        if cfg.modele.is_empty() { return Err("Choisissez un modèle dans « Mon IA ».".into()) }
        let e = Equipe { a, c, id, m, n: cfg.agents.max(1) as usize };
        match corriger { Some((n, t)) => { e.etape(n, "corrige une étape", &t); if let Ok(s) = a.lire(id).and_then(|p| p.etape(n).map(|x| x.scene.clone())) { e.scene(&s) } if m.arrete() { Ok(()) } else { a.terminer(id).map(|_| ()) } } None => e.tout() }
    });
    if let Err(e) = r { m.casser(e) }
    let j = m.jetons.load(Relaxed);
    let _ = a.modifier(id, |p| { p.jetons += j; let e = verrou(&m.erreur).clone(); if !e.is_empty() { p.dire(e) } Ok(()) });
    m.fini.store(true, Relaxed)
}
pub type EnCours = Mutex<HashMap<String, Arc<Marche>>>;

#[cfg(test)]
mod essais {
    use super::*;
    #[test] fn adresses() {
        let c = |f: &str, u: &str| Config { fournisseur: f.into(), url: u.into(), ..Default::default() }.verifier().is_ok();
        assert!(c("claude", "") && c("local", "http://localhost:1234/v1") && c("local", "http://192.168.1.20:11434/v1") && c("autre", "https://exemple.fr/v1"));
        assert!(!c("autre", "http://exemple.fr/v1") && !c("autre", "http://8.8.8.8/v1") && !c("autre", "http://localhost.exemple.fr/v1") && !c("autre", "http://localhost:80@exemple.fr/v1") && !c("", "") && !c("autre", "ftp://x"));
    }
    #[test] fn cle_cachee() {
        let mut c = Config::default();
        c.mettre_cle(" secret ").unwrap();
        assert!(!serde_json::to_string(&c).unwrap().contains("secret"));
        assert_eq!(c.cle(), "secret");
    }
}

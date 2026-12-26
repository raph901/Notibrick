//! Salle locale : l'appareil qui invite sert l'application et la notice aux autres, sur le réseau de la maison.
//! Rien ne passe par Internet. Un petit serveur HTTP sans dépendance, ouvert seulement pendant la partie.
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeSet, HashMap},
    io::{BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket},
    sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, Arc, Condvar, Mutex, MutexGuard},
    time::{Duration, Instant},
};

const PORT: u16 = 47370;
const PORT_ANNONCE: u16 = 47375;
const APPEL: &[u8] = b"notices3d?1";
const MAX_JOUEURS: usize = 4;
const ABSENT: u128 = 40_000;

/// Ce que le serveur va chercher dans l'application : (chemin) -> (octets, type, en-tête CSP).
pub type Fichier = (Vec<u8>, String, Option<String>);
pub type Source = Box<dyn Fn(&str) -> Option<Fichier> + Send + Sync>;

struct Joueur { k: u32, nom: String, dessin: u64, couleur: u64, vu: Instant, pos: u64 }
struct Partie {
    v: u64, infos: Value, code: String, cles: HashMap<String, u32>, j: Vec<Joueur>, suite: u32,
    faites: BTreeSet<u64>, pretes: BTreeSet<u64>, mode: u64, lance: bool, eq: Vec<u32>,
    essais: u32, attente: Option<Instant>, fermee: bool, visites: u32,
}
pub struct Salle { p: Mutex<Partie>, bouge: Condvar, stop: AtomicBool, actifs: AtomicUsize, source: Source, pub port: u16 }

/// Hasard du système, fait pour les secrets : code de la salle et clés des joueurs.
fn hasard() -> u64 { let mut b = [0u8; 8]; getrandom::fill(&mut b).expect("hasard du système"); u64::from_ne_bytes(b) }
fn texte(v: &Value, n: usize) -> String { v.as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(n).collect::<String>().trim().into() }
fn etapes(v: &Value) -> BTreeSet<u64> { v.as_array().into_iter().flatten().take(5000).filter_map(Value::as_u64).filter(|n| (1..=5000).contains(n)).collect() }

impl Salle {
    /// Ouvre la salle. `infos` décrit la notice (id, nom, etapes…), `faites` les étapes déjà cochées.
    pub fn ouvrir(infos: Value, faites: &Value, moi: &Value, source: Source) -> Result<Arc<Salle>, String> {
        let ecoute = (PORT..PORT + 5).find_map(|p| TcpListener::bind((Ipv4Addr::UNSPECIFIED, p)).ok())
            .or_else(|| TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()).ok_or("La salle ne peut pas s'ouvrir sur cet appareil.")?;
        let port = ecoute.local_addr().map_err(|e| e.to_string())?.port();
        ecoute.set_nonblocking(true).map_err(|e| e.to_string())?;
        let s = Arc::new(Salle {
            p: Mutex::new(Partie {
                v: 1, infos, code: format!("{:06}", hasard() % 1_000_000), cles: HashMap::new(), j: vec![], suite: 1, faites: etapes(faites), pretes: BTreeSet::new(),
                mode: 1, lance: false, eq: vec![], essais: 0, attente: None, fermee: false, visites: 0,
            }),
            bouge: Condvar::new(), stop: AtomicBool::new(false), actifs: AtomicUsize::new(0), source, port,
        });
        s.entrer(moi);
        let t = s.clone();
        std::thread::spawn(move || t.servir(ecoute));
        let t = s.clone();
        std::thread::spawn(move || t.annoncer());
        Ok(s)
    }
    fn p(&self) -> MutexGuard<'_, Partie> { self.p.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn code(&self) -> String { self.p().code.clone() }
    pub fn fermer(&self) { self.p().fermee = true; self.stop.store(true, SeqCst); self.bouge.notify_all() }

    fn entrer(&self, moi: &Value) -> Option<u32> {
        let mut p = self.p();
        if p.j.len() >= MAX_JOUEURS || p.fermee { return None }
        let k = p.suite;
        p.suite += 1;
        let libre = |n: u64, f: &dyn Fn(&Joueur) -> u64, max: u64| (0..max).map(|i| (n + i) % max).find(|x| p.j.iter().all(|j| f(j) != *x)).unwrap_or(n % max);
        let j = Joueur { k, nom: texte(&moi["nom"], 12), dessin: libre(moi["dessin"].as_u64().unwrap_or(k as u64 - 1), &|j| j.dessin, 8), couleur: libre(moi["couleur"].as_u64().unwrap_or(k as u64 - 1), &|j| j.couleur, 6), vu: Instant::now(), pos: 0 };
        p.j.push(j);
        // on peut arriver quand la partie est commencée : le partage est refait avec tout le monde
        if p.lance { p.eq = p.j.iter().map(|j| j.k).collect() }
        p.v += 1;
        self.bouge.notify_all();
        Some(k)
    }
    fn vue(p: &Partie, k: u32) -> Value {
        json!({ "v": p.v, "moi": k, "notice": p.infos, "mode": p.mode, "lance": p.lance, "eq": p.eq, "faites": p.faites, "pretes": p.pretes, "fermee": p.fermee, "visites": p.visites,
            "joueurs": p.j.iter().enumerate().map(|(i, j)| json!({ "k": j.k, "nom": j.nom, "dessin": j.dessin, "couleur": j.couleur, "pos": j.pos, "hote": i == 0 && j.k == 1, "ici": j.k == k || j.vu.elapsed().as_millis() < ABSENT })).collect::<Vec<_>>() })
    }
    /// Une action d'un joueur. Seul l'hôte (1) peut régler la salle ou enlever quelqu'un.
    pub fn faire(&self, k: u32, a: &Value) -> Value {
        let mut p = self.p();
        let hote = k == 1;
        let n = a["n"].as_u64().filter(|n| (1..=5000).contains(n));
        let mut change = true;
        match (a["quoi"].as_str().unwrap_or(""), n) {
            ("fait", Some(n)) => { if a["oui"] == false { p.faites.remove(&n); } else { p.faites.insert(n); } }
            ("prete", Some(n)) => { p.pretes.insert(n); }
            ("ici", Some(n)) => { if let Some(j) = p.j.iter_mut().find(|j| j.k == k) { j.pos = n } }
            ("moi", _) => {
                let (d, c) = (a["dessin"].as_u64().unwrap_or(0) % 8, a["couleur"].as_u64().unwrap_or(0) % 6);
                let (d, c) = (if p.j.iter().any(|j| j.k != k && j.dessin == d) { None } else { Some(d) }, if p.j.iter().any(|j| j.k != k && j.couleur == c) { None } else { Some(c) });
                if let Some(j) = p.j.iter_mut().find(|j| j.k == k) { j.nom = texte(&a["nom"], 12); if let Some(d) = d { j.dessin = d } if let Some(c) = c { j.couleur = c } }
            }
            ("mode", _) if hote => p.mode = a["mode"].as_u64().unwrap_or(1).clamp(1, 2),
            ("lancer", _) if hote => { p.lance = true; p.eq = p.j.iter().map(|j| j.k).collect(); p.pretes.clear() }
            ("zero", _) if hote => { p.faites.clear(); p.pretes.clear() }
            ("enlever", _) if hote && a["k"].as_u64() != Some(1) => { let x = a["k"].as_u64().unwrap_or(0) as u32; Self::sortir(&mut p, x) }
            ("partir", _) if !hote => Self::sortir(&mut p, k),
            _ => change = false,
        }
        if change { p.v += 1; self.bouge.notify_all() }
        Self::vue(&p, k)
    }
    fn sortir(p: &mut Partie, k: u32) { p.j.retain(|j| j.k != k); p.cles.retain(|_, x| *x != k); p.eq.retain(|x| *x != k) }
    /// Attend une nouveauté après la version `v` (25 s au plus), puis rend l'état.
    pub fn attendre(&self, k: u32, v: u64) -> Option<Value> {
        let fin = Instant::now() + Duration::from_secs(25);
        let mut p = self.p();
        loop {
            let revient = { let j = p.j.iter_mut().find(|j| j.k == k)?; let r = j.vu.elapsed().as_millis() >= ABSENT; j.vu = Instant::now(); r };
            if revient { p.v += 1; self.bouge.notify_all() }
            if p.v != v || p.fermee { return Some(Self::vue(&p, k)) }
            let r = fin.saturating_duration_since(Instant::now());
            if r.is_zero() { return Some(Self::vue(&p, k)) }
            p = self.bouge.wait_timeout(p, r.min(Duration::from_secs(5))).unwrap_or_else(|e| e.into_inner()).0;
        }
    }

    // ---------- réseau
    fn servir(self: Arc<Self>, ecoute: TcpListener) {
        while !self.stop.load(SeqCst) {
            match ecoute.accept() {
                Ok((flux, de)) => {
                    if !locale(de.ip()) || self.actifs.load(SeqCst) >= 64 { continue }
                    self.actifs.fetch_add(1, SeqCst);
                    let s = self.clone();
                    std::thread::spawn(move || { let _ = s.client(flux); s.actifs.fetch_sub(1, SeqCst); });
                }
                Err(_) => std::thread::sleep(Duration::from_millis(30)),
            }
        }
    }
    /// Répond aux applications voisines qui cherchent une salle (sans donner le code).
    fn annoncer(&self) {
        let Ok(u) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, PORT_ANNONCE)) else { return };
        let _ = u.set_read_timeout(Some(Duration::from_millis(500)));
        let mut b = [0u8; 64];
        while !self.stop.load(SeqCst) {
            if let Ok((n, de)) = u.recv_from(&mut b) {
                if &b[..n] == APPEL && locale(de.ip()) {
                    let p = self.p();
                    let r = json!({ "port": self.port, "notice": p.infos["nom"], "nom": p.j.first().map(|j| j.nom.clone()), "dessin": p.j.first().map(|j| j.dessin) }).to_string();
                    drop(p);
                    let _ = u.send_to(r.as_bytes(), de);
                }
            }
        }
    }
    fn client(&self, mut flux: TcpStream) -> std::io::Result<()> {
        flux.set_nonblocking(false)?;
        flux.set_read_timeout(Some(Duration::from_secs(10)))?;
        flux.set_write_timeout(Some(Duration::from_secs(30)))?;
        let Some(q) = Demande::lire(&flux)? else { return repondre(&mut flux, 400, "text/plain", b"", &[]) };
        let (st, ty, corps, plus) = self.reponse(&q);
        repondre(&mut flux, st, &ty, &corps, &plus)
    }
    fn reponse(&self, q: &Demande) -> (u16, String, Vec<u8>, Vec<(String, String)>) {
        let rien = |st: u16| (st, "text/plain; charset=utf-8".to_string(), vec![], vec![]);
        let js = |v: Value| (200, "application/json".to_string(), v.to_string().into_bytes(), vec![]);
        // l'adresse doit être un nombre : empêche un site d'Internet de se faire passer pour la salle
        if !q.hote.rsplit_once(':').map_or(q.hote.as_str(), |x| x.0).parse::<Ipv4Addr>().is_ok() { return rien(403) }
        let qui = || q.cle.as_ref().and_then(|c| self.p().cles.get(c).copied());
        let (chemin, args) = q.chemin.split_once('?').unwrap_or((&q.chemin, ""));
        match (q.methode.as_str(), chemin) {
            ("POST", c) if !q.maison => { let _ = c; rien(403) }
            ("POST", "/api/entrer") => {
                if let Some(k) = qui() { return js(json!({ "ok": true, "k": k })) }
                let v: Value = serde_json::from_slice(&q.corps).unwrap_or_default();
                {
                    let mut p = self.p();
                    if p.attente.is_some_and(|t| t > Instant::now()) { return js(json!({ "ok": false, "raison": "attendre" })) }
                    if v["code"].as_str().map(|c| c.replace(' ', "")) != Some(p.code.clone()) {
                        p.essais += 1;
                        if p.essais % 8 == 0 { p.attente = Some(Instant::now() + Duration::from_secs(60)) }
                        return js(json!({ "ok": false, "raison": "code" }))
                    }
                }
                let Some(k) = self.entrer(&v["moi"]) else { return js(json!({ "ok": false, "raison": "plein" })) };
                let cle = format!("{:016x}{:016x}", hasard(), hasard());
                self.p().cles.insert(cle.clone(), k);
                let mut r = js(json!({ "ok": true, "k": k }));
                r.3.push(("Set-Cookie".into(), format!("n3d{}={cle}; Path=/; HttpOnly; SameSite=Strict; Max-Age=86400", self.port)));
                r
            }
            ("POST", "/api/faire") => match qui() { Some(k) => js(self.faire(k, &serde_json::from_slice(&q.corps).unwrap_or_default())), None => rien(401) },
            ("GET", "/api/attendre") => {
                let v = args.strip_prefix("v=").and_then(|v| v.parse().ok()).unwrap_or(0);
                match qui().and_then(|k| self.attendre(k, v)) { Some(e) => js(e), None => rien(401) }
            }
            ("GET", c) if c.starts_with("/n/") => {
                if qui().is_none() || c[3..].split('/').next() != self.p().infos["id"].as_str() { return rien(401) }
                match (self.source)(c) { Some((b, t, _)) => (200, t, b, vec![("Cache-Control".into(), "max-age=86400".into())]), None => rien(404) }
            }
            ("GET", "/invite.js") => (200, "text/javascript; charset=utf-8".into(), include_bytes!("invite.js").to_vec(), vec![]),
            ("GET", c) => {
                let c = if c == "/" { "/index.html" } else { c };
                let Some((mut b, t, csp)) = (self.source)(c) else { return rien(404) };
                let mut plus = vec![("X-Frame-Options".to_string(), "DENY".to_string())];
                if c == "/index.html" {
                    { let mut p = self.p(); p.visites += 1; p.v += 1; self.bouge.notify_all(); }
                    // un texte tout de suite, pour ne jamais laisser une page blanche
                    if let Some(i) = b.windows(5).position(|w| w == b"<body").and_then(|i| b[i..].iter().position(|c| *c == b'>').map(|j| i + j + 1)) {
                        b.splice(i..i, *b"<div id=\"n3dc\" style=\"font:600 20px system-ui,sans-serif;text-align:center;padding:30vh 20px 0\">Connexion \xc3\xa0 la salle\xe2\x80\xa6</div><style>#bib{display:none}</style>");
                    }
                    if let Some(i) = b.windows(7).position(|w| w == b"<script") { b.splice(i..i, *b"<script src=\"/invite.js\"></script>"); }
                    plus.push(("Cache-Control".into(), "no-store".into()));
                    if let Some(x) = csp { plus.push(("Content-Security-Policy".into(), x)) }
                }
                (200, t, b, plus)
            }
            _ => rien(405),
        }
    }
}
struct Demande { methode: String, chemin: String, hote: String, cle: Option<String>, maison: bool, corps: Vec<u8> }
impl Demande {
    fn lire(flux: &TcpStream) -> std::io::Result<Option<Demande>> {
        let port = flux.local_addr()?.port();
        let mut r = BufReader::new(flux.take(16 * 1024));
        let mut l = String::new();
        r.read_line(&mut l)?;
        let mut m = l.split_whitespace();
        let (Some(methode), Some(chemin)) = (m.next().map(String::from), m.next().map(String::from)) else { return Ok(None) };
        let (mut hote, mut cle, mut maison, mut n) = (String::new(), None, false, 0usize);
        loop {
            l.clear();
            if r.read_line(&mut l)? == 0 { return Ok(None) }
            let Some((k, v)) = l.trim_end().split_once(':') else { break };
            let v = v.trim();
            match k.to_ascii_lowercase().as_str() {
                "host" => hote = v.into(),
                "x-n3d" => maison = true,
                "content-length" => n = v.parse().unwrap_or(0),
                "cookie" => cle = v.split(';').filter_map(|c| c.trim().split_once('=')).find(|c| c.0 == format!("n3d{port}")).map(|c| c.1.into()),
                _ => {}
            }
        }
        if n > 8 * 1024 || !chemin.starts_with('/') || chemin.contains("..") { return Ok(None) }
        let mut corps = vec![0; n];
        r.read_exact(&mut corps)?;
        Ok(Some(Demande { methode, chemin, hote, cle, maison, corps }))
    }
}
fn repondre(f: &mut TcpStream, st: u16, ty: &str, corps: &[u8], plus: &[(String, String)]) -> std::io::Result<()> {
    let mut e = format!("HTTP/1.1 {st} {}\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n", if st == 200 { "OK" } else { "Non" }, corps.len());
    for (k, v) in plus { e += &format!("{k}: {v}\r\n") }
    e += "\r\n";
    f.write_all(e.as_bytes())?;
    f.write_all(corps)?;
    f.flush()?;
    // on laisse le téléphone finir de lire avant de raccrocher (Windows coupe sinon les envois trop vite)
    let _ = f.shutdown(std::net::Shutdown::Write);
    let _ = f.set_read_timeout(Some(Duration::from_secs(5)));
    let mut b = [0u8; 512];
    while matches!(f.read(&mut b), Ok(n) if n > 0) {}
    Ok(())
}
/// Réseau de la maison seulement.
fn locale(ip: IpAddr) -> bool { match ip { IpAddr::V4(i) => i.is_private() || i.is_loopback() || i.is_link_local(), IpAddr::V6(i) => i.is_loopback() } }

/// Adresses de cet appareil avec le nom de la carte réseau, la plus probable d'abord.
pub fn adresses() -> Vec<(Ipv4Addr, String)> {
    let route = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok().and_then(|u| { u.connect("192.0.2.1:9").ok()?; match u.local_addr().ok()?.ip() { IpAddr::V4(i) => Some(i), _ => None } });
    let mut l: Vec<(u8, Ipv4Addr, String)> = if_addrs::get_if_addrs().unwrap_or_default().into_iter().filter_map(|i| match i.ip() {
        IpAddr::V4(ip) if ip.is_private() => Some((rang(&i.name, ip, Some(ip) == route), ip, i.name)),
        _ => None,
    }).collect();
    l.sort();
    l.dedup_by_key(|x| x.1);
    l.into_iter().map(|x| (x.1, x.2)).collect()
}
/// 0 = la bonne carte à coup sûr, 3 = carte virtuelle (VPN, machine virtuelle), que les téléphones ne voient pas.
fn rang(nom: &str, ip: Ipv4Addr, route: bool) -> u8 {
    let n = nom.to_lowercase();
    let faux = ["virtual", "vethernet", "vmware", "vmnet", "vbox", "hyper-v", "docker", "wsl", "br-", "tun", "tap", "vpn", "wireguard", "tailscale", "zerotier", "hamachi", "nord", "proton", "radmin", "bluetooth", "loopback"].iter().any(|x| n.contains(x)) || ip.octets()[..3] == [192, 168, 56];
    let maison = ip.octets()[0] == 192;
    match (faux, route, maison) { (true, ..) => 3, (_, true, _) => 0, (_, _, true) => 1, _ => 2 }
}
/// QR code : un tracé SVG (une case = 1), et le nombre de cases.
pub fn qr(t: &str) -> Value {
    match qrcodegen::QrCode::encode_text(t, qrcodegen::QrCodeEcc::Medium) {
        Ok(q) => {
            let mut d = String::new();
            for y in 0..q.size() { for x in 0..q.size() { if q.get_module(x, y) { d += &format!("M{x} {y}h1v1h-1z") } } }
            json!({ "d": d, "n": q.size() })
        }
        Err(_) => Value::Null,
    }
}
/// Cherche les salles ouvertes autour (1,5 s).
pub fn chercher() -> Vec<Value> {
    let Ok(u) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) else { return vec![] };
    let _ = u.set_broadcast(true);
    let _ = u.set_read_timeout(Some(Duration::from_millis(200)));
    let mut buts = vec![Ipv4Addr::BROADCAST];
    for i in if_addrs::get_if_addrs().unwrap_or_default() { if let if_addrs::IfAddr::V4(a) = i.addr { if let Some(b) = a.broadcast { buts.push(b) } } }
    // certaines box bloquent les messages à tous : on demande aussi à chaque appareil du voisinage
    for (ip, _) in adresses().into_iter().take(2) { let [x, y, z, _] = ip.octets(); for h in 1..255 { let _ = u.send_to(APPEL, (Ipv4Addr::new(x, y, z, h), PORT_ANNONCE)); } }
    let (fin, mut o, mut b) = (Instant::now() + Duration::from_millis(1500), Map::new(), [0u8; 1024]);
    let mut envoi = Instant::now();
    while Instant::now() < fin {
        if envoi <= Instant::now() { for x in &buts { let _ = u.send_to(APPEL, SocketAddr::from((*x, PORT_ANNONCE))); } envoi = Instant::now() + Duration::from_millis(500) }
        if let Ok((n, de)) = u.recv_from(&mut b) {
            if let (Ok(v), true) = (serde_json::from_slice::<Value>(&b[..n]), locale(de.ip())) {
                if let Some(p) = v["port"].as_u64().filter(|p| (1..=65535).contains(p)) {
                    let url = format!("http://{}:{p}/", de.ip());
                    o.insert(url.clone(), json!({ "url": url, "notice": texte(&v["notice"], 80), "nom": texte(&v["nom"], 12), "dessin": v["dessin"].as_u64().unwrap_or(0) % 8 }));
                }
            }
        }
    }
    o.into_iter().map(|x| x.1).collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    fn salle() -> Arc<Salle> {
        Salle::ouvrir(json!({ "id": "petit", "nom": "Petit" }), &json!([1, 2]), &json!({ "nom": "Léo" }), Box::new(|c| match c {
            "/index.html" => Some((b"<html><body><script src=x></script>".to_vec(), "text/html".into(), Some("default-src 'self'".into()))),
            "/n/petit/1/notice.json" => Some((b"{}".to_vec(), "application/json".into(), None)), _ => None })).unwrap()
    }
    fn http(port: u16, brut: &str) -> (u16, String) {
        let mut f = TcpStream::connect(("127.0.0.1", port)).unwrap();
        f.write_all(brut.replace("PORT", &port.to_string()).as_bytes()).unwrap();
        let mut s = String::new();
        f.read_to_string(&mut s).unwrap();
        (s[9..12].parse().unwrap(), s)
    }
    fn poste(port: u16, chemin: &str, cookie: &str, corps: &str) -> (u16, String) {
        http(port, &format!("POST {chemin} HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\nX-N3D: 1\r\nCookie: {cookie}\r\nContent-Length: {}\r\n\r\n{corps}", corps.len()))
    }
    #[test] fn partie_a_deux() {
        let s = salle();
        let p = s.port;
        assert!(http(p, "GET / HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n\r\n").1.contains("/invite.js"));
        assert!(http(p, "GET / HTTP/1.1\r\nHost: 192.168.1.4:PORT\r\n\r\n").0 == 200);
        assert_eq!(s.faire(1, &Value::Null)["visites"], 2);
        assert_eq!(http(p, "GET / HTTP/1.1\r\nHost: mechant.com\r\n\r\n").0, 403);
        assert_eq!(http(p, "GET /n/petit/1/notice.json HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\n\r\n").0, 401);
        assert_eq!(http(p, "POST /api/entrer HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\nContent-Length: 0\r\n\r\n").0, 403);
        assert!(poste(p, "/api/entrer", "", r#"{"code":"abc"}"#).1.contains("\"code\""));
        let r = poste(p, "/api/entrer", "", &json!({ "code": s.code(), "moi": { "nom": "Zoé\n", "dessin": 0 } }).to_string()).1;
        let c = r.split("Set-Cookie: ").nth(1).unwrap().split(';').next().unwrap().to_string();
        assert_eq!(http(p, &format!("GET /n/petit/1/notice.json HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\nCookie: {c}\r\n\r\n")).0, 200);
        assert_eq!(http(p, &format!("GET /n/autre/1/notice.json HTTP/1.1\r\nHost: 127.0.0.1:PORT\r\nCookie: {c}\r\n\r\n")).0, 401);
        assert!(!poste(p, "/api/faire", &c, r#"{"quoi":"lancer"}"#).1.contains("\"lance\":true"));
        let v = s.faire(1, &json!({ "quoi": "lancer" }));
        assert_eq!((v["lance"].clone(), v["eq"].clone(), v["joueurs"][1]["nom"].clone(), v["joueurs"][1]["dessin"].clone()), (json!(true), json!([1, 2]), json!("Zoé"), json!(1)));
        let t = { let s = s.clone(); let v = v["v"].as_u64().unwrap(); std::thread::spawn(move || s.attendre(1, v)) };
        std::thread::sleep(Duration::from_millis(80));
        poste(p, "/api/faire", &c, r#"{"quoi":"fait","n":7}"#);
        assert_eq!(t.join().unwrap().unwrap()["faites"], json!([1, 2, 7]));
        poste(p, "/api/faire", &c, r#"{"quoi":"partir"}"#);
        assert_eq!(poste(p, "/api/faire", &c, "{}").0, 401);
        for _ in 0..12 { poste(p, "/api/entrer", "", r#"{"code":"000"}"#); }
        assert!(poste(p, "/api/entrer", "", &json!({ "code": s.code() }).to_string()).1.contains("attendre"));
        s.fermer();
    }
    #[test] fn bonne_adresse() {
        let a = |n: &str, i: [u8; 4], r| rang(n, i.into(), r);
        assert!(a("Ethernet", [192, 168, 1, 20], true) < a("vEthernet (WSL)", [172, 20, 0, 1], false));
        assert!(a("Ethernet", [192, 168, 1, 20], false) < a("NordLynx VPN", [10, 5, 0, 2], true));
        assert!(a("Ethernet 3", [192, 168, 1, 20], false) < a("Ethernet 2", [192, 168, 56, 1], true));
    }
    #[test] fn dessin_qr() { let q = qr("http://192.168.1.20:47370/#123456"); assert!(q["n"].as_u64().unwrap() >= 21 && q["d"].as_str().unwrap().len() > 100); }
}

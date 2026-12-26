pub mod donnees;
pub mod ldraw;
pub mod noms;
pub mod pare_feu;
pub mod pieces;
pub mod atelier;
pub mod consignes;
pub mod ia;
pub mod mcp;
pub mod parts;
pub mod salle;
pub mod sens;
pub mod souple;
pub mod moteur;
pub mod vision;
use donnees::{Donnees, Res};
use salle::Salle;
use serde_json::{json, Value};
use std::{path::Path, sync::{Arc, Mutex}, time::{SystemTime, UNIX_EPOCH}};
use tauri::{http, ipc, Emitter, Manager, State};

struct Appli { d: Mutex<Donnees>, message: Mutex<Option<String>>, salle: Mutex<Option<Arc<Salle>>>, atelier: Mutex<Option<Arc<atelier::Atelier>>>, marches: ia::EnCours }

fn maintenant() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }
fn verrou<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

#[tauri::command]
fn etat(a: State<Appli>) -> Value {
    let mut v = verrou(&a.d).etat();
    if let Some(m) = verrou(&a.message).take() { v["message"] = m.into() }
    v
}
#[tauri::command]
fn sauver(a: State<Appli>, id: String, progression: Value) -> Res<()> { verrou(&a.d).sauver(&id, &progression) }
#[tauri::command(async)]
fn importer(app: tauri::AppHandle, a: State<'_, Appli>, request: ipc::Request<'_>) -> Res<Value> {
    let ipc::InvokeBody::Raw(b) = request.body() else { return Err("Ce fichier ne s'ouvre pas.".into()) };
    let nom = entete(&request, "x-nom").unwrap_or_else(|| "Modèle".into());
    let (id, avis) = ajouter(&app, &a, b, &nom)?;
    let mut v = verrou(&a.d).etat();
    v["recue"] = id.into();
    v["avis"] = avis.into();
    Ok(v)
}
/// En-tête texte, écrit en %XX par la page.
fn entete(r: &ipc::Request<'_>, k: &str) -> Option<String> {
    let s = r.headers().get(k)?.to_str().ok()?.as_bytes();
    let (mut o, mut i) = (vec![], 0);
    while i < s.len() {
        match (s[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok())) { (b'%', Some(x)) => { o.push(x); i += 3 } (c, _) => { o.push(c); i += 1 } }
    }
    String::from_utf8(o).ok()
}
/// Notice prête (.notice), ou modèle LDraw / Studio à convertir.
fn ajouter(app: &tauri::AppHandle, a: &Appli, b: &[u8], nom: &str) -> Res<(String, String)> {
    if donnees::est_notice(b) { return Ok((verrou(&a.d).importer(b, maintenant())?, String::new())) }
    let titre: String = Path::new(nom).file_stem().and_then(|s| s.to_str()).unwrap_or("Modèle").replace('_', " ").trim().chars().take(60).collect();
    let titre = if titre.is_empty() { "Modèle".into() } else { titre };
    let mut biblio = atelier::biblio(&pieces_bin(app)?)?;
    let n = ldraw::convertir(b, &titre, &mut biblio, include_str!("../donnees/couleurs.json"))?;
    Ok((verrou(&a.d).installer_modele(&titre, &n, maintenant())?, n.avis))
}
#[tauri::command]
fn image(a: State<'_, Appli>, request: ipc::Request<'_>) -> Res<()> {
    let ipc::InvokeBody::Raw(b) = request.body() else { return Err("Image refusée.".into()) };
    verrou(&a.d).image(&entete(&request, "x-id").unwrap_or_default(), &entete(&request, "x-nom").unwrap_or_default(), b)
}
#[tauri::command]
fn retirer(a: State<Appli>, id: String) -> Res<Value> { let d = verrou(&a.d); d.retirer(&id)?; Ok(d.etat()) }
#[tauri::command]
fn reprendre(a: State<Appli>, texte: String) -> Res<Value> { let d = verrou(&a.d); d.reprendre(&texte)?; Ok(d.etat()) }
#[tauri::command]
fn copier(app: tauri::AppHandle, a: State<Appli>) -> Res<String> {
    let non = |e: String| format!("La copie n'a pas pu être enregistrée ({e}).");
    let dir = app.path().download_dir().or_else(|_| app.path().document_dir()).or_else(|_| app.path().home_dir()).map_err(|e| non(e.to_string()))?;
    let p = (1..).map(|i| dir.join(if i == 1 { "Ma progression.json".into() } else { format!("Ma progression {i}.json") })).find(|p| !p.exists()).unwrap();
    std::fs::write(&p, verrou(&a.d).copie()).map_err(|e| non(e.to_string()))?;
    Ok(p.display().to_string())
}
// ---------- construire à plusieurs, chacun son écran
fn la_salle(app: &tauri::AppHandle) -> Res<Arc<Salle>> { verrou(&app.state::<Appli>().salle).clone().ok_or_else(|| "La salle est fermée.".into()) }
#[tauri::command(async)]
fn salle_ouvrir(app: tauri::AppHandle, id: String, faites: Value, moi: Value) -> Res<Value> {
    let a = app.state::<Appli>();
    if let Some(s) = verrou(&a.salle).take() { s.fermer() }
    let (racine, infos) = { let d = verrou(&a.d); (d.racine.clone(), d.ajoutees().into_iter().find(|v| v["id"] == id.as_str()).ok_or("Notice inconnue.")?) };
    let h = app.clone();
    let s = Salle::ouvrir(infos, &faites, &moi, Box::new(move |c| {
        if let Some(n) = c.strip_prefix("/n/") { return (Donnees { racine: racine.clone() }).servir(&format!("/{n}")).map(|(b, t)| (b, t.to_string(), None)) }
        h.asset_resolver().get(c.trim_start_matches('/').to_string()).map(|f| (f.bytes().to_vec(), f.mime_type().to_string(), f.csp_header().map(String::from)))
    }))?;
    let (code, port) = (s.code(), s.port);
    let l: Vec<Value> = salle::adresses().iter().map(|(i, nom)| json!({ "nom": nom, "adresse": format!("{i}:{port}"), "qr": salle::qr(&format!("http://{i}:{port}/#{code}")) })).collect();
    *verrou(&a.salle) = Some(s.clone());
    Ok(json!({ "code": code, "adresses": l, "etat": s.faire(1, &Value::Null) }))
}
#[tauri::command]
fn salle_faire(app: tauri::AppHandle, action: Value) -> Res<Value> { Ok(la_salle(&app)?.faire(1, &action)) }
#[tauri::command]
async fn salle_attendre(app: tauri::AppHandle, v: u64) -> Res<Value> {
    let s = la_salle(&app)?;
    tauri::async_runtime::spawn_blocking(move || s.attendre(1, v)).await.ok().flatten().ok_or_else(|| "La salle est fermée.".into())
}
#[tauri::command]
fn salle_fermer(app: tauri::AppHandle) { if let Some(s) = verrou(&app.state::<Appli>().salle).take() { s.fermer() } }
/// Le pare-feu laisse-t-il entrer les téléphones ?
#[tauri::command]
async fn salle_acces() -> bool { tauri::async_runtime::spawn_blocking(pare_feu::ok).await.unwrap_or(true) }
#[tauri::command]
async fn salle_autoriser() -> bool { tauri::async_runtime::spawn_blocking(|| pare_feu::demander() && pare_feu::ok()).await.unwrap_or(false) }
#[tauri::command]
async fn salle_chercher() -> Vec<Value> { tauri::async_runtime::spawn_blocking(salle::chercher).await.unwrap_or_default() }

// ---------- notices papier et IA de la personne
fn pieces_bin(app: &tauri::AppHandle) -> Res<std::path::PathBuf> { app.path().resolve("donnees/pieces.bin", tauri::path::BaseDirectory::Resource).map_err(|e| e.to_string()) }
fn l_atelier(app: &tauri::AppHandle) -> Res<Arc<atelier::Atelier>> {
    let a = app.state::<Appli>();
    let mut g = verrou(&a.atelier);
    if let Some(x) = &*g { return Ok(x.clone()) }
    let racine = verrou(&a.d).racine.clone();
    let mut x = atelier::Atelier::new(racine.clone(), atelier::biblio(&pieces_bin(app)?)?);
    x.projets = atelier::partage(&racine).join("projets");
    let x = Arc::new(x);
    *g = Some(x.clone());
    Ok(x)
}
fn marche(app: &tauri::AppHandle, id: &str) -> Option<Arc<ia::Marche>> { verrou(&app.state::<Appli>().marches).get(id).cloned() }
#[tauri::command(async)]
fn projets(app: tauri::AppHandle) -> Res<Value> {
    let at = l_atelier(&app)?;
    // une notice finie par un logiciel d'IA s'installe ici
    for p in at.liste().iter().filter(|p| p.a_installer) { if at.terminer(&p.id).is_err() { let _ = at.modifier(&p.id, |p| { p.a_installer = false; Ok(()) }); } }
    // notice faite par une version plus ancienne : refaite une fois, sans toucher à l'avancement
    for p in at.liste().iter().filter(|p| !p.notice.is_empty() && p.fab < atelier::FABRICATION) { let neuve = verrou(&app.state::<Appli>().d).ajoutees().iter().any(|v| v["id"] == p.notice.as_str()); if !neuve || at.terminer(&p.id).is_err() { let _ = at.modifier(&p.id, |p| { p.fab = atelier::FABRICATION; Ok(()) }); } }
    Ok(at.liste().iter().map(|p| {
        let m = marche(&app, &p.id);
        let actif = m.as_ref().is_some_and(|m| !m.fini.load(std::sync::atomic::Ordering::Relaxed));
        let montage: u32 = p.plan.iter().filter(|x| x.genre == "montage").map(|x| x.a + 1 - x.de).sum();
        let lues = p.plan.iter().filter(|x| x.genre == "montage").flat_map(|x| x.de..=x.a).filter(|n| p.etapes.iter().any(|e| e.page == *n) || p.fait.iter().any(|f| *f == format!("vide:{n}"))).count();
        json!({ "id": p.id, "nom": p.nom, "pages": p.pages, "plan": !p.plan.is_empty(), "montage": montage, "lues": lues, "pieces": p.pieces.len(), "etapes": p.etapes.len(), "valides": p.etapes.iter().filter(|e| e.valide).count(), "relues": p.etapes.iter().filter(|e| e.valide && e.relue).count(),
            "doutes": p.etapes.iter().enumerate().filter(|x| !x.1.doute.is_empty()).map(|(i, e)| json!([e.n, i + 1, e.page, e.doute])).collect::<Vec<_>>(),
            "liste": p.etapes.iter().map(|e| json!([e.n, e.page])).collect::<Vec<_>>(), "derniere": p.etapes.iter().filter(|e| e.valide).map(|e| e.n).next_back(), "version": p.journal.iter().rev().find(|j| j.1.starts_with("La notice 3D")).map(|j| j.0), "journal": p.journal.iter().rev().take(6).collect::<Vec<_>>(), "notice": p.notice, "jetons": p.jetons, "actif": actif, "marche": m.as_ref().filter(|_| actif).map(|m| m.etat()), "erreur": m.map(|m| verrou(&m.erreur).clone()).unwrap_or_default() })
    }).collect::<Vec<_>>().into())
}
#[tauri::command(async)]
fn projet_creer(app: tauri::AppHandle, nom: String) -> Res<String> { l_atelier(&app)?.creer(&nom) }
#[tauri::command(async)]
fn projet_page(app: tauri::AppHandle, request: ipc::Request<'_>) -> Res<()> {
    let ipc::InvokeBody::Raw(b) = request.body() else { return Err("Page refusée.".into()) };
    l_atelier(&app)?.ajouter_page(&entete(&request, "x-id").unwrap_or_default(), entete(&request, "x-page").and_then(|x| x.parse().ok()).unwrap_or(0), b)
}
/// La page (etape = 0) ou l'étape à côté de sa page.
#[tauri::command(async)]
fn projet_image(app: tauri::AppHandle, id: String, page: u32, etape: u32) -> Res<ipc::Response> {
    let a = l_atelier(&app)?;
    if etape > 0 { return a.outil(&id, "voir_etape", &json!({ "etape": etape })).and_then(|r| r.images.into_iter().next().ok_or("Pas d'image.".into())).map(ipc::Response::new) }
    a.lire(&id)?;
    std::fs::read(a.page(&id, page)).map(ipc::Response::new).map_err(|e| e.to_string())
}
#[tauri::command(async)]
fn projet_lancer(app: tauri::AppHandle, id: String, etape: u32, texte: String) -> Res<()> {
    let at = l_atelier(&app)?;
    at.lire(&id)?;
    let cfg = ia::Config::lire(&at.racine);
    if cfg.fournisseur.is_empty() || cfg.modele.is_empty() { return Err("Choisissez d'abord votre IA dans « Mon IA ».".into()) }
    let a = app.state::<Appli>();
    let mut g = verrou(&a.marches);
    if g.values().any(|m| !m.fini.load(std::sync::atomic::Ordering::Relaxed)) { return Err("Une notice est déjà en cours. Attendez la fin ou arrêtez-la.".into()) }
    let m = Arc::new(ia::Marche { limite: cfg.limite, ..Default::default() });
    g.insert(id.clone(), m.clone());
    drop(g);
    let corriger = (etape > 0).then(|| (etape, texte.chars().take(500).collect()));
    std::thread::spawn(move || ia::lancer(&at, &cfg, &id, &m, corriger));
    Ok(())
}
#[tauri::command]
fn projet_arreter(app: tauri::AppHandle, id: String) { if let Some(m) = marche(&app, &id) { m.stop.store(true, std::sync::atomic::Ordering::Relaxed) } }
#[tauri::command(async)]
fn projet_supprimer(app: tauri::AppHandle, id: String) -> Res<()> {
    if marche(&app, &id).is_some_and(|m| !m.fini.load(std::sync::atomic::Ordering::Relaxed)) { return Err("Arrêtez d'abord le travail en cours.".into()) }
    l_atelier(&app)?.supprimer(&id)
}
#[tauri::command(async)]
fn projet_terminer(app: tauri::AppHandle, id: String) -> Res<()> { l_atelier(&app)?.terminer(&id).map(|_| ()) }
/// Le fichier pour Claude va dans Téléchargements : tout le monde sait le retrouver.
fn paquet_claude(app: &tauri::AppHandle) -> std::path::PathBuf { app.path().download_dir().ok().filter(|d| d.is_dir()).or_else(|| app.path().home_dir().ok().map(|d| d.join("Downloads")).filter(|d| d.is_dir())).unwrap_or_else(|| atelier::partage(&verrou(&app.state::<Appli>().d).racine)) }
#[tauri::command(async)]
fn claude_brancher(app: tauri::AppHandle) -> Res<Value> {
    let f = mcp::paquet(&paquet_claude(&app))?;
    Ok(json!({ "fichier": f, "dossier": f.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy()), "ouvert": mcp::ouvrir(&f) }))
}
#[tauri::command(async)]
fn claude_montrer(app: tauri::AppHandle, quoi: String) -> Res<bool> {
    if quoi == "claude" { return Ok(mcp::claude()) }
    let f = paquet_claude(&app).join(mcp::PAQUET);
    if !f.exists() { mcp::paquet(&paquet_claude(&app))?; }
    Ok(mcp::montrer(&f))
}
/// Dernière version où les outils donnés à Claude ont changé : en dessous, Claude doit réinstaller.
const OUTILS_MIN: [u32; 3] = [1, 7, 0];
#[tauri::command]
fn claude_vu(a: State<Appli>) -> Value {
    let mut v = { let p = atelier::partage(&verrou(&a.d).racine);
        // les premières versions ne laissaient pas de signe de vie : leur fichier d'installation les trahit
        mcp::vu(&p).unwrap_or_else(|| if p.join(mcp::PAQUET).exists() { json!({ "version": "1.5", "quand": 0 }) } else { Value::Null }) };
    // Claude garde sa propre copie du programme : après une mise à jour, il faut la remplacer
    if v.is_object() { let n: Vec<u32> = v["version"].as_str().unwrap_or("0").split('.').filter_map(|x| x.parse().ok()).collect(); v["ancien"] = (n < OUTILS_MIN.to_vec()).into() }
    v
}
#[tauri::command]
fn ia_lire(a: State<Appli>) -> Value {
    let c = ia::Config::lire(&verrou(&a.d).racine);
    json!({ "fournisseur": c.fournisseur, "url": c.url, "modele": c.modele, "agents": c.agents, "limite": c.limite, "cle": !c.coffre.is_empty(), "version": env!("CARGO_PKG_VERSION"), "exe": std::env::current_exe().ok(), "mcp": cfg!(desktop) })
}
/// Ouvre une page utile dans le navigateur. Seulement celles de cette liste.
#[tauri::command(async)]
fn ouvrir_site(quoi: String) -> bool { mcp::site(&quoi) }
/// Réglage reçu de la page. La clé enregistrée ne ressort jamais vers la page.
fn ia_config(a: &Appli, c: &Value, cle: Option<String>) -> Res<ia::Config> {
    let racine = verrou(&a.d).racine.clone();
    let mut n = ia::Config::lire(&racine);
    let t = |k: &str| c[k].as_str().unwrap_or("").trim().chars().take(300).collect::<String>();
    // la clé d'un fournisseur ne part jamais chez un autre
    let avant = (n.fournisseur.clone(), n.base());
    n.fournisseur = t("fournisseur"); n.url = t("url"); n.modele = t("modele");
    if (n.fournisseur.clone(), n.base()) != avant { n.coffre.clear() }
    n.agents = c["agents"].as_u64().unwrap_or(3).clamp(1, 8) as u32;
    n.limite = c["limite"].as_u64().unwrap_or(3_000_000).clamp(50_000, 1_000_000_000);
    if let Some(k) = cle { n.mettre_cle(&k)? }
    Ok(n)
}
#[tauri::command]
fn ia_regler(a: State<Appli>, config: Value, cle: Option<String>) -> Res<()> { let n = ia_config(&a, &config, cle)?; n.verifier()?; n.ecrire(&verrou(&a.d).racine) }
#[tauri::command]
async fn ia_modeles(app: tauri::AppHandle, config: Value, cle: Option<String>) -> Res<Vec<String>> {
    let n = ia_config(&app.state::<Appli>(), &config, cle)?;
    tauri::async_runtime::spawn_blocking(move || ia::modeles(&n)).await.map_err(|e| e.to_string())?
}
#[tauri::command]
fn ia_oublier(a: State<Appli>) -> Res<()> { ia::Config::default().ecrire(&verrou(&a.d).racine) }

/// Fichier .notice ouvert depuis l'explorateur (double-clic).
fn ouvrir(app: &tauri::AppHandle, args: &[String], dossier: &Path) {
    let a = app.state::<Appli>();
    for f in args.iter().skip(1).filter(|f| f.to_lowercase().ends_with(".notice")) {
        let r = std::fs::read(dossier.join(f)).map_err(|e| e.to_string()).and_then(|b| verrou(&a.d).importer(&b, maintenant()));
        *verrou(&a.message) = Some(match r { Ok(_) => "La notice est ajoutée. Elle marche sans Internet.".into(), Err(e) => e });
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn lancer() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, dossier| {
            ouvrir(app, &args, Path::new(&dossier));
            if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }
            let _ = app.emit("ouvrir", ());
        }))
        .register_asynchronous_uri_scheme_protocol("notices", |ctx, req, rep| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || {
                let racine = verrou(&app.state::<Appli>().d).racine.clone();
                let r = http::Response::builder().header("Access-Control-Allow-Origin", "*");
                rep.respond(match (Donnees { racine }).servir(req.uri().path()) {
                    Some((b, t)) => r.header("Content-Type", t).header("Cache-Control", "max-age=31536000").body(b),
                    None => r.status(404).body(vec![]),
                }.unwrap())
            });
        })
        .invoke_handler(tauri::generate_handler![etat, sauver, importer, image, retirer, copier, reprendre, salle_ouvrir, salle_faire, salle_attendre, salle_fermer, salle_chercher, salle_acces, salle_autoriser, projets, projet_creer, projet_page, projet_image, projet_lancer, projet_arreter, projet_supprimer, projet_terminer, ia_lire, ia_regler, ia_modeles, ia_oublier, claude_brancher, claude_montrer, claude_vu, ouvrir_site])
        .setup(|app| {
            let d = Donnees::ouvrir(app.path().app_data_dir()?)?;
            app.manage(Appli { d: Mutex::new(d), message: Mutex::new(None), salle: Mutex::new(None), atelier: Mutex::new(None), marches: Default::default() });
            // le programme lancé par une IA (MCP) retrouve ainsi les pièces
            let racine = verrou(&app.state::<Appli>().d).racine.clone();
            let part = atelier::partage(&racine);
            let _ = std::fs::create_dir_all(&part);
            // projets de la version 1.5.0
            if part != racine && racine.join("projets").exists() && !part.join("projets").exists() { let _ = std::fs::rename(racine.join("projets"), part.join("projets")); }
            if let Ok(f) = pieces_bin(app.handle()) { let _ = std::fs::write(part.join("mcp.json"), json!({ "pieces": f }).to_string()); }
            ouvrir(app.handle(), &std::env::args().collect::<Vec<_>>(), &std::env::current_dir().unwrap_or_default());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("L'application n'a pas pu démarrer")
}

//! Serveur MCP (entrée et sortie standard) : Claude Desktop, Claude Code, Codex… travaillent sur les projets avec les mêmes outils.
use crate::{atelier::*, consignes, donnees::Res};
use base64::Engine;
use serde_json::{json, Value};
use std::{io::{BufRead, Write}, path::PathBuf, sync::{Arc, Mutex}};

const VERSIONS: [&str; 5] = ["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
fn infos() -> Value { json!({ "name": "mes-notices-3d", "title": "Mes notices 3D", "version": env!("CARGO_PKG_VERSION") }) }

fn atelier() -> Res<Atelier> {
    let racine = std::env::var_os("NOTICES_DONNEES").map(PathBuf::from).or_else(racine).ok_or("Le dossier de l'application est introuvable.")?;
    // l'application écrit où se trouve sa bibliothèque à chaque démarrage
    let part = partage(&racine);
    let f = std::fs::read(part.join("mcp.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()).and_then(|v| v["pieces"].as_str().map(PathBuf::from)).filter(|p| p.exists())
        .or_else(|| Some(std::env::current_exe().ok()?.parent()?.join("donnees/pieces.bin"))).ok_or("Ouvrez une fois l'application Mes notices 3D.")?;
    let mut a = Atelier::new(racine, biblio(&f)?);
    a.projets = part.join("projets");
    a.dehors = true;
    Ok(a)
}
fn choisir(a: &Atelier, v: &Value) -> Res<String> {
    let l = a.liste();
    match v["projet"].as_str().filter(|x| !x.is_empty()) {
        Some(p) => l.iter().find(|x| x.id == p || x.nom.to_lowercase() == p.to_lowercase()).map(|x| x.id.clone()).ok_or_else(|| format!("Projet « {p} » inconnu. Utilise lister_projets.")),
        None => l.iter().find(|x| x.notice.is_empty()).or(l.first()).map(|x| x.id.clone()).ok_or_else(|| "Aucune notice papier. Dans l'application Mes notices 3D, choisissez « Ajouter une notice », puis le PDF.".into()),
    }
}
fn les_outils() -> Vec<Value> {
    let mut l: Vec<Value> = outils().into_iter().map(|(n, d, mut p)| { p["properties"]["projet"] = json!({ "type": "string", "description": "id du projet ; le plus récent si absent" }); json!({ "name": n, "description": d, "inputSchema": p }) }).collect();
    l.insert(0, json!({ "name": "lister_projets", "description": "Notices papier ajoutées dans l'application, avec leur avancement.", "inputSchema": { "type": "object", "properties": {} } }));
    l.insert(1, json!({ "name": "consigne", "description": "À appeler en premier par le chef : comment convertir une notice papier en notice 3D. Un sous-agent appelle directement prochaine_part.", "inputSchema": { "type": "object", "properties": { "projet": { "type": "string" } } } }));
    l
}
fn appeler(a: &Atelier, nom: &str, args: &Value) -> Value {
    let r = match nom {
        "lister_projets" => Ok(Reponse { texte: { let l = a.liste(); if l.is_empty() { "Aucune notice papier. La personne doit d'abord ajouter son PDF dans l'application Mes notices 3D.".into() } else { l.iter().map(|p| format!("{} : « {} », {} pages, {} étapes validées sur {}{}", p.id, p.nom, p.pages, p.etapes.iter().filter(|e| e.valide).count(), p.etapes.len(), if p.notice.is_empty() { "" } else { ", notice 3D installée" })).collect::<Vec<_>>().join("\n") } }, images: vec![] }),
        "consigne" => choisir(a, args).map(|id| Reponse { texte: consignes::mcp(&format!("le projet « {id} »")), images: vec![] }),
        _ => choisir(a, args).and_then(|id| { let mut v = args.clone(); if let Some(o) = v.as_object_mut() { o.remove("force"); } a.outil(&id, nom, &v) }),
    };
    match r {
        Ok(r) => { let mut c = vec![json!({ "type": "text", "text": r.texte })]; c.extend(r.images.iter().map(|b| json!({ "type": "image", "data": base64::engine::general_purpose::STANDARD.encode(b), "mimeType": "image/jpeg" }))); json!({ "content": c, "isError": false }) }
        Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
    }
}
/// Répond à une demande. `None` : simple notification.
fn repondre(a: &Res<Atelier>, m: &Value) -> Option<Value> {
    let id = m.get("id").filter(|x| !x.is_null())?.clone();
    let p = &m["params"];
    let v = p["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    let erreur = |c: i32, t: &str, d: Value| Some(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": c, "message": t, "data": d } }));
    if let Some(v) = v { if v != VERSIONS[0] { return erreur(-32022, "Unsupported protocol version", json!({ "supported": VERSIONS, "requested": v })) } }
    let liste = |k: &str, l: Value| json!({ k: l, "ttlMs": 3_600_000, "cacheScope": "public" });
    let capacites = json!({ "tools": {}, "prompts": {} });
    let aide = "Convertit une notice papier de briques en notice 3D. Commence par l'outil « consigne ».";
    let mut r = match m["method"].as_str().unwrap_or("") {
        "initialize" => { let d = p["protocolVersion"].as_str().unwrap_or(""); json!({ "protocolVersion": if VERSIONS[1..].contains(&d) { d } else { VERSIONS[1] }, "capabilities": capacites, "serverInfo": infos(), "instructions": aide }) }
        "server/discover" => json!({ "supportedVersions": VERSIONS, "capabilities": capacites, "serverInfo": infos(), "instructions": aide, "ttlMs": 3_600_000, "cacheScope": "public" }),
        "ping" => json!({}),
        "tools/list" => liste("tools", les_outils().into()),
        "prompts/list" => liste("prompts", json!([{ "name": "convertir", "title": "Convertir ma notice papier en 3D", "description": "Fait travailler plusieurs agents pour construire le modèle, étape par étape.", "arguments": [{ "name": "projet", "description": "Notice à convertir (la plus récente si vide)", "required": false }] }])),
        "prompts/get" if p["name"] == "convertir" => { let q = p["arguments"]["projet"].as_str().filter(|x| !x.is_empty()).map_or("la notice papier la plus récente (vois lister_projets)".to_string(), |x| format!("le projet « {x} »")); json!({ "description": "Convertir une notice papier en 3D", "messages": [{ "role": "user", "content": { "type": "text", "text": consignes::mcp(&q) } }] }) }
        "tools/call" => match a {
            Ok(a) => { let n = p["name"].as_str().unwrap_or(""); if !les_outils().iter().any(|o| o["name"] == n) { return erreur(-32602, "Outil inconnu", Value::Null) } appeler(a, n, &p["arguments"]) }
            Err(e) => json!({ "content": [{ "type": "text", "text": e }], "isError": true }),
        },
        _ => return erreur(-32601, "Method not found", Value::Null),
    };
    if v.is_some() || m["method"] == "server/discover" { r["resultType"] = "complete".into(); r["_meta"]["io.modelcontextprotocol/serverInfo"] = infos() }
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": r }))
}
pub fn servir() {
    let a = Arc::new(atelier());
    let sortie = Arc::new(Mutex::new(std::io::stdout()));
    let mut fils: Vec<std::thread::JoinHandle<()>> = vec![];
    for l in std::io::stdin().lock().lines() {
        let Ok(l) = l else { break };
        if l.trim().is_empty() { continue }
        let (a, sortie) = (a.clone(), sortie.clone());
        fils.retain(|f| !f.is_finished());
        // chaque demande a son fil : plusieurs sous-agents peuvent travailler en même temps
        fils.push(std::thread::spawn(move || {
            let r = match serde_json::from_str::<Value>(&l) { Ok(m) => { saluer(&m); repondre(&a, &m) } Err(_) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } })) };
            if let Some(r) = r { let mut s = verrou(&sortie); let _ = writeln!(s, "{r}"); let _ = s.flush(); }
        }))
    }
    for f in fils { let _ = f.join(); }
}

pub const PAQUET: &str = "Mes notices 3D pour Claude.mcpb";
/// Paquet d'installation en un clic pour Claude (.mcpb) : un zip avec ce programme et sa fiche.
pub fn paquet(dossier: &std::path::Path) -> Res<PathBuf> {
    let non = |e: String| format!("Le fichier pour Claude ne peut pas être créé ({e}).");
    let exe = std::env::current_exe().map_err(|e| non(e.to_string()))?;
    let nom = if cfg!(windows) { "mes-notices-3d.exe" } else { "mes-notices-3d" };
    let fiche = json!({
        "manifest_version": "0.3", "name": "mes-notices-3d", "display_name": "Mes notices 3D", "version": env!("CARGO_PKG_VERSION"),
        "description": "Transforme une notice papier de briques en notice 3D, avec l'application Mes notices 3D.", "author": { "name": "Mes notices 3D" }, "icon": "icon.png",
        "server": { "type": "binary", "entry_point": format!("server/{nom}"), "mcp_config": { "command": format!("${{__dirname}}/server/{nom}"), "args": ["--mcp"], "env": {} } },
        "compatibility": { "platforms": [if cfg!(windows) { "win32" } else if cfg!(target_os = "macos") { "darwin" } else { "linux" }] },
        "tools": les_outils().iter().map(|o| json!({ "name": o["name"], "description": o["description"] })).collect::<Vec<_>>(), "prompts_generated": true
    });
    let mut l = vec![("manifest.json".to_string(), serde_json::to_vec_pretty(&fiche).unwrap_or_default(), 0o644), ("icon.png".into(), include_bytes!("../icons/icon.png").to_vec(), 0o644), (format!("server/{nom}"), std::fs::read(&exe).map_err(|e| non(e.to_string()))?, 0o755)];
    // bibliothèque livrée à côté du programme sous Windows
    if let Some(b) = exe.parent().and_then(|p| std::fs::read(p.join("WebView2Loader.dll")).ok()) { l.push(("server/WebView2Loader.dll".into(), b, 0o644)) }
    std::fs::create_dir_all(dossier).map_err(|e| non(e.to_string()))?;
    let f = dossier.join(PAQUET);
    let mut z = zip::ZipWriter::new(std::fs::File::create(&f).map_err(|e| non(e.to_string()))?);
    for (n, b, m) in l { z.start_file(n, zip::write::SimpleFileOptions::default().unix_permissions(m)).map_err(|e| non(e.to_string()))?; z.write_all(&b).map_err(|e| non(e.to_string()))? }
    z.finish().map_err(|e| non(e.to_string()))?;
    Ok(f)
}
#[cfg(windows)]
mod sys {
    use std::{ffi::OsStr, os::windows::{ffi::OsStrExt, process::CommandExt}, path::Path};
    use windows_sys::Win32::UI::{Shell::*, WindowsAndMessaging::SW_SHOWNORMAL};
    fn large(s: &OsStr) -> Vec<u16> { s.encode_wide().chain([0]).collect() }
    fn lancer(quoi: &OsStr) -> bool { let (v, p) = (large("open".as_ref()), large(quoi)); unsafe { ShellExecuteW(std::ptr::null_mut(), v.as_ptr(), p.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) as isize > 32 } }
    /// Windows sait-il que Claude ouvre ces fichiers ? Sinon il poserait une question incompréhensible.
    fn connu() -> bool {
        let e = large(".mcpb".as_ref());
        [ASSOCSTR_FRIENDLYAPPNAME, ASSOCSTR_APPID, ASSOCSTR_EXECUTABLE].iter().any(|k| {
            let mut b = [0u16; 600];
            let mut n = b.len() as u32;
            let r = unsafe { AssocQueryStringW(ASSOCF_NONE, *k, e.as_ptr(), std::ptr::null(), b.as_mut_ptr(), &mut n) };
            r == 0 && String::from_utf16_lossy(&b[..(n as usize).min(b.len())]).to_lowercase().contains("claude")
        })
    }
    pub fn ouvrir(f: &Path) -> bool { connu() && lancer(f.as_os_str()) }
    pub fn montrer(f: &Path) -> bool { std::process::Command::new(crate::pare_feu::systeme("explorer.exe")).raw_arg(format!("/select,\"{}\"", f.display())).spawn().is_ok() }
    pub fn claude() -> bool { lancer("claude://".as_ref()) }
    pub fn web(u: &str) -> bool { lancer(u.as_ref()) }
}
#[cfg(not(windows))]
mod sys {
    use std::path::Path;
    fn lancer(a: &std::ffi::OsStr) -> bool { std::process::Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(a).spawn().is_ok() }
    pub fn ouvrir(f: &Path) -> bool { lancer(f.as_os_str()) }
    pub fn montrer(f: &Path) -> bool { f.parent().is_some_and(|d| lancer(d.as_os_str())) }
    pub fn claude() -> bool { lancer("claude://".as_ref()) }
    pub fn web(u: &str) -> bool { lancer(u.as_ref()) }
}
/// Ouvre le fichier avec Claude ; le montre dans son dossier ; ouvre Claude.
pub use sys::{claude, montrer, ouvrir};
pub const SITES: [(&str, &str); 9] = [
    ("claude-app", "https://claude.ai/download"), ("claude-credit", "https://platform.claude.com/settings/billing"), ("claude-cle", "https://platform.claude.com/settings/keys"),
    ("openai-credit", "https://platform.openai.com/settings/organization/billing/overview"), ("openai-cle", "https://platform.openai.com/api-keys"),
    ("gemini-credit", "https://aistudio.google.com/apikey"), ("gemini-cle", "https://aistudio.google.com/apikey"),
    ("lmstudio", "https://lmstudio.ai/"), ("ollama", "https://ollama.com/download"),
];
pub fn site(k: &str) -> bool { SITES.iter().find(|s| s.0 == k).is_some_and(|s| sys::web(s.1)) }
/// Signe de vie laissé quand un logiciel d'IA démarre ce programme : l'application sait alors que le branchement marche.
pub fn vu(partage: &std::path::Path) -> Option<Value> { serde_json::from_slice(&std::fs::read(partage.join("branche.json")).ok()?).ok() }
fn saluer(m: &Value) {
    if m["method"] != "initialize" && m["method"] != "server/discover" { return }
    let c = m["params"]["clientInfo"]["name"].as_str().or(m["params"]["_meta"]["io.modelcontextprotocol/clientInfo"]["name"].as_str()).unwrap_or("");
    if let Some(r) = std::env::var_os("NOTICES_DONNEES").map(PathBuf::from).or_else(racine) { let _ = std::fs::write(partage(&r).join("branche.json"), json!({ "quand": maintenant(), "version": env!("CARGO_PKG_VERSION"), "logiciel": c.chars().take(60).collect::<String>() }).to_string()); }
}

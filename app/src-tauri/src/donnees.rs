//! Notices ajoutées et progression, dans le dossier de données de l'application.
//! Aucun accès réseau. Aucun code venant d'une notice n'est exécuté : JSON et images seulement.
use serde_json::{json, Map, Value};
use std::{fs, io::{Cursor, Read, Write}, path::{Path, PathBuf}};

const MAX_FICHIER: u64 = 80 << 20;
const MAX_TOTAL: u64 = 400 << 20;
pub const MARQUE: &str = "mes-notices-3d/progression";

pub type Res<T> = Result<T, String>;
fn err<E: std::fmt::Display>(quoi: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{quoi} ({e})")
}

pub struct Donnees { pub racine: PathBuf }

pub fn id_valide(id: &str) -> bool {
    !id.is_empty() && id.len() <= 60 && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        // noms réservés par Windows
        && !matches!(id, "con" | "prn" | "aux" | "nul") && !(id.len() == 4 && (id.starts_with("com") || id.starts_with("lpt")))
}
pub fn fichier_valide(n: &str) -> bool {
    matches!(n, "notice.json" | "infos.json") || n.strip_suffix(".webp").is_some_and(id_valide)
}
/// Vrai pour une archive .notice (et non un fichier Studio ou LDraw).
pub fn est_notice(b: &[u8]) -> bool {
    b.starts_with(b"PK") && zip::ZipArchive::new(Cursor::new(b)).is_ok_and(|z| z.index_for_name("infos.json").is_some())
}
/// Écriture sûre : fichier temporaire puis renommage, pour ne jamais perdre l'ancien en cas de coupure.
fn ecrire(p: &Path, b: &[u8]) -> std::io::Result<()> {
    let t = p.with_extension("tmp");
    let mut f = fs::File::create(&t)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    fs::rename(&t, p)
}

impl Donnees {
    pub fn ouvrir(racine: PathBuf) -> Res<Self> {
        fs::create_dir_all(racine.join("notices")).map_err(err("Le dossier de l'application ne peut pas être créé."))?;
        fs::create_dir_all(racine.join("progression")).map_err(err("Le dossier de l'application ne peut pas être créé."))?;
        Ok(Self { racine })
    }
    fn dossier(&self, id: &str) -> PathBuf { self.racine.join("notices").join(id) }
    fn prog(&self, id: &str) -> PathBuf { self.racine.join("progression").join(format!("{id}.json")) }

    pub fn ajoutees(&self) -> Vec<Value> {
        let mut l: Vec<Value> = fs::read_dir(self.racine.join("notices")).into_iter().flatten().flatten()
            .filter_map(|d| {
                let id = d.file_name().into_string().ok().filter(|i| id_valide(i))?;
                let v: Value = serde_json::from_slice(&fs::read(d.path().join("infos.json")).ok()?).ok()?;
                (v["id"] == id.as_str()).then_some(v)
            }).collect();
        l.sort_by_key(|v| v["v"].as_u64());
        l
    }
    pub fn progressions(&self) -> Map<String, Value> {
        fs::read_dir(self.racine.join("progression")).into_iter().flatten().flatten().filter_map(|d| {
            let id = d.file_name().to_str()?.strip_suffix(".json")?.to_string();
            let v = nettoyer(&serde_json::from_slice(&fs::read(d.path()).ok()?).ok()?)?;
            id_valide(&id).then_some((id, v))
        }).collect()
    }
    pub fn etat(&self) -> Value { json!({ "ajoutees": self.ajoutees(), "progressions": self.progressions() }) }

    pub fn sauver(&self, id: &str, p: &Value) -> Res<()> {
        if !id_valide(id) { return Err("Notice inconnue.".into()) }
        let v = nettoyer(p).ok_or("Progression illisible.")?;
        ecrire(&self.prog(id), v.to_string().as_bytes()).map_err(err("La progression n'est pas enregistrée."))
    }
    /// Lit un fichier .notice (une archive zip) et l'installe. Tout est vérifié avant de remplacer l'ancienne version.
    pub fn importer(&self, octets: &[u8], maintenant: u64) -> Res<String> {
        let non = || "Ce fichier n'est pas une notice 3D, ou il est abîmé.".to_string();
        let mut z = zip::ZipArchive::new(Cursor::new(octets)).map_err(|_| non())?;
        if z.len() > 500 { return Err(non()) }
        let mut infos: Option<Value> = None;
        let mut fichiers: Vec<(String, Vec<u8>)> = vec![];
        let mut total = 0u64;
        let mut est_sachets = false;
        for i in 0..z.len() {
            let f = z.by_index(i).map_err(|_| non())?;
            let nom = f.name().map_err(|_| non())?.to_string();
            if !fichier_valide(&nom) { return Err(non()) }
            let mut b = vec![];
            f.take(MAX_FICHIER + 1).read_to_end(&mut b).map_err(|_| non())?;
            total += b.len() as u64;
            if b.len() as u64 > MAX_FICHIER || total > MAX_TOTAL { return Err("Cette notice est trop grosse.".into()) }
            match nom.as_str() {
                "infos.json" => infos = Some(serde_json::from_slice(&b).map_err(|_| non())?),
                "notice.json" => {
                    let v: Value = serde_json::from_slice(&b).map_err(|_| non())?;
                    let notice = v["D"]["etapes"].is_array() && v["G3"]["et"].is_array() && v["GEO"].is_string();
                    let sachets = v["type"] == "sachets" && v["sacs"].is_array() && v["pieces"].is_array();
                    if !notice && !sachets { return Err(non()) }
                    est_sachets = sachets;
                    fichiers.push((nom, b))
                }
                _ => fichiers.push((nom, b)),
            }
        }
        let s = infos.ok_or_else(non)?;
        let id = s["id"].as_str().filter(|i| id_valide(i)).ok_or_else(non)?.to_string();
        if !fichiers.iter().any(|f| f.0 == "notice.json") { return Err(non()) }
        let texte = |k: &str| s[k].as_str().map(|t| t.chars().take(80).collect::<String>());
        let nombre = |k: &str| s[k].as_u64().ok_or_else(non);
        let mut propre = json!({ "id": id, "nom": texte("nom").ok_or_else(non)?, "auteur": texte("auteur").unwrap_or_default(), "pieces": nombre("pieces")?, "v": maintenant });
        if est_sachets {
            propre["type"] = "sachets".into();
            propre["sacs"] = nombre("sacs")?.into();
        } else {
            propre["etapes"] = nombre("etapes")?.into();
            if let Some(set) = s["set"].as_str().filter(|i| id_valide(i)) { propre["set"] = set.into() }
        }

        self.installer(&id, &propre, &fichiers)?;
        Ok(id)
    }
    /// Remplace la notice d'un coup : l'ancienne reste en place si l'écriture échoue.
    fn installer(&self, id: &str, propre: &Value, fichiers: &[(String, Vec<u8>)]) -> Res<()> {
        let (cible, neuf, vieux) = (self.dossier(id), self.racine.join("ajout.tmp"), self.racine.join("ancien.tmp"));
        let disque = err::<std::io::Error>("La notice ne peut pas être enregistrée sur le disque.");
        let _ = fs::remove_dir_all(&neuf);
        let _ = fs::remove_dir_all(&vieux);
        fs::create_dir_all(&neuf).map_err(&disque)?;
        for (n, b) in fichiers { fs::write(neuf.join(n), b).map_err(&disque)? }
        fs::write(neuf.join("infos.json"), propre.to_string()).map_err(&disque)?;
        if cible.exists() { fs::rename(&cible, &vieux).map_err(&disque)? }
        if let Err(e) = fs::rename(&neuf, &cible) {
            let _ = fs::rename(&vieux, &cible);
            return Err(disque(e))
        }
        let _ = fs::remove_dir_all(&vieux);
        Ok(())
    }
    /// Modèle LDraw ou Studio converti : la page dessinera ensuite les images.
    pub fn installer_modele(&self, titre: &str, n: &crate::ldraw::Notice, maintenant: u64) -> Res<String> {
        let mut id = String::from("modele");
        for c in titre.to_lowercase().chars() {
            let c = match c { 'à' | 'â' | 'ä' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'î' | 'ï' => 'i', 'ô' | 'ö' => 'o', 'ù' | 'û' | 'ü' => 'u', 'ç' => 'c', c => c };
            if c.is_ascii_alphanumeric() { if id == "modele" { id.push('-') } id.push(c) } else if !id.ends_with('-') { id.push('-') }
            if id.len() >= 40 { break }
        }
        let id = id.trim_end_matches('-').to_string();
        let propre = json!({ "id": id, "nom": titre, "auteur": n.auteur, "etapes": n.etapes, "pieces": n.pieces, "v": maintenant, "source": "ldraw" });
        self.installer(&id, &propre, &[("notice.json".into(), n.json.clone())])?;
        Ok(id)
    }
    /// Image dessinée par la page pour un modèle converti.
    pub fn image(&self, id: &str, nom: &str, b: &[u8]) -> Res<()> {
        let d = self.dossier(id);
        let infos: Value = fs::read(d.join("infos.json")).ok().filter(|_| id_valide(id)).and_then(|b| serde_json::from_slice(&b).ok()).ok_or("Notice inconnue.")?;
        if infos["source"] != "ldraw" || !matches!(nom, "pieces.webp" | "couverture.webp") || b.len() as u64 > MAX_FICHIER { return Err("Image refusée.".into()) }
        ecrire(&d.join(nom), b).map_err(err("L'image n'est pas enregistrée."))
    }
    pub fn retirer(&self, id: &str) -> Res<()> {
        if !id_valide(id) { return Err("Notice inconnue.".into()) }
        fs::remove_dir_all(self.dossier(id)).map_err(err("Le retrait n'a pas marché."))
    }
    pub fn copie(&self) -> String {
        serde_json::to_string_pretty(&json!({ "format": MARQUE, "progressions": self.progressions() })).unwrap_or_default()
    }
    pub fn reprendre(&self, texte: &str) -> Res<()> {
        let non = "Ce fichier n'est pas une copie de progression.";
        let v: Value = serde_json::from_str(texte.trim_start_matches('\u{feff}')).map_err(|_| non)?;
        let l = v["progressions"].as_object().filter(|_| v["format"] == MARQUE).ok_or(non)?;
        if l.iter().any(|(id, p)| !id_valide(id) || nettoyer(p).is_none()) { return Err(non.into()) }
        l.iter().try_for_each(|(id, p)| self.sauver(id, p))
    }
    /// Fichier demandé par la page : /<notice>/<version>/<fichier>
    pub fn servir(&self, chemin: &str) -> Option<(Vec<u8>, &'static str)> {
        let p: Vec<&str> = chemin.trim_start_matches('/').split('/').collect();
        let [id, _, f] = p[..] else { return None };
        if !id_valide(id) || !fichier_valide(f) { return None }
        Some((fs::read(self.dossier(id).join(f)).ok()?, if f.ends_with(".webp") { "image/webp" } else { "application/json" }))
    }
}
fn nettoyer(p: &Value) -> Option<Value> {
    // rangement par sachets : { "sachet_référence": nombre }
    if let Some(r) = p["r"].as_object() {
        let r: Map<String, Value> = r.iter().take(20000)
            .filter(|(k, _)| k.len() <= 60 && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
            .filter_map(|(k, v)| Some((k.clone(), v.as_u64().filter(|n| *n <= 999_999_999)?.into()))).collect();
        return Some(json!({ "r": r, "at": p["at"].as_u64().unwrap_or(0) }))
    }
    let faites: Vec<u64> = p["faites"].as_array()?.iter().take(5000).filter_map(Value::as_u64).filter(|n| (1..=5000).contains(n)).collect();
    Some(json!({ "faites": faites, "cur": p["cur"].as_u64().unwrap_or(1).clamp(1, 5000), "at": p["at"].as_u64().unwrap_or(0) }))
}

#[cfg(test)]
mod essais {
    use super::*;
    fn d(n: &str) -> Donnees {
        let p = std::env::temp_dir().join(format!("notices-essai-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        Donnees::ouvrir(p).unwrap()
    }
    fn zip_(l: &[(&str, &str)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
        for (n, t) in l { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(t.as_bytes()).unwrap() }
        z.finish().unwrap().into_inner()
    }
    const N: &str = r#"{"D":{"etapes":[]},"G3":{"et":[]},"GEO":""}"#;
    const I: &str = r#"{"id":"petit","nom":"Petit","auteur":"X","etapes":3,"pieces":4,"plus":"non"}"#;
    #[test] fn progression() {
        let d = d("p");
        d.sauver("essai", &json!({"faites":[1,2,-4,"x"],"cur":3,"at":9})).unwrap();
        assert_eq!(d.progressions()["essai"], json!({"faites":[1,2],"cur":3,"at":9}));
        assert!(d.sauver("../x", &json!({"faites":[]})).is_err());
        let c = d.copie();
        d.sauver("essai", &json!({"faites":[],"cur":1,"at":10})).unwrap();
        d.reprendre(&c).unwrap();
        assert_eq!(d.progressions()["essai"]["cur"], 3);
        assert!(d.reprendre("{}").is_err() && d.reprendre("bof").is_err());
    }
    #[test] fn sachets() {
        let d = d("s");
        d.sauver("rangement", &json!({"r":{"1_300501":1,"../x":3,"2_6":-1},"at":5})).unwrap();
        assert_eq!(d.progressions()["rangement"], json!({"r":{"1_300501":1},"at":5}));
        let i = r#"{"id":"set","nom":"Set","auteur":"L","type":"sachets","sacs":2,"pieces":4}"#;
        d.importer(&zip_(&[("infos.json", i), ("notice.json", r#"{"type":"sachets","sacs":[],"pieces":[]}"#)]), 1).unwrap();
        assert_eq!(d.ajoutees()[0]["sacs"], 2);
    }
    #[test] fn notice() {
        let d = d("n");
        assert_eq!(d.importer(&zip_(&[("infos.json", I), ("notice.json", N), ("etapes-01.webp", "a")]), 1).unwrap(), "petit");
        assert_eq!(d.ajoutees()[0]["plus"], Value::Null);
        assert_eq!(d.servir("/petit/1/etapes-01.webp").unwrap().0, b"a");
        // archives piégées : sortir du dossier, écrire un programme
        for n in ["../../piege.webp", "/etc/x.webp", "C:\\x.webp", "a/b.webp", "x.exe", "index.html"] { assert!(d.importer(&zip_(&[("infos.json", I), ("notice.json", N), (n, "x")]), 1).is_err(), "{n}"); }
        assert!(d.importer(&zip_(&[("infos.json", &I.replace("petit", "../x")), ("notice.json", N)]), 1).is_err());
        assert!(d.servir("/petit/1/../../x").is_none() && d.servir("/petit/1/infos.txt").is_none());
        d.importer(&zip_(&[("infos.json", I), ("notice.json", N)]), 2).unwrap();
        assert_eq!((d.ajoutees().len(), d.ajoutees()[0]["v"].as_u64()), (1, Some(2)));
        assert!(d.servir("/petit/2/etapes-01.webp").is_none());
        for m in [&b"pas un zip"[..], &zip_(&[("../mal.webp", "a"), ("infos.json", I), ("notice.json", N)]), &zip_(&[("infos.json", I)]), &zip_(&[("infos.json", I), ("notice.json", "{}")])] { assert!(d.importer(m, 3).is_err()) }
        assert_eq!(d.ajoutees()[0]["v"], 2);
        d.retirer("petit").unwrap();
        assert!(d.ajoutees().is_empty() && d.retirer("petit").is_err());
    }
}

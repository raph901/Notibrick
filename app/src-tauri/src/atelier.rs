//! Atelier de conversion : le projet (pages, étapes, pièces) et les outils donnés à l'IA, la même liste pour la clé API et pour MCP.
use crate::{consignes, parts, donnees::{id_valide, Donnees, Res}, ldraw, moteur::*, pieces::Biblio, vision::*};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::{BTreeMap, HashMap}, fs, path::{Path, PathBuf}, sync::{Mutex, MutexGuard}, time::{Duration, SystemTime, UNIX_EPOCH}};

const COULEURS: &str = include_str!("../donnees/couleurs.json");
/// Numéros BrickLink ou anciens qui n'existent pas tels quels dans LDraw. Les autres sont suivis automatiquement.
const ALIAS: [(&str, &str); 2] = [("x223", "33320"), ("4623b", "4623")];
const PRINCIPAL: &str = "principal";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PieceP { pub cle: String, pub dessin: String, pub couleur: u32, #[serde(default)] pub nom: String, #[serde(default)] pub total: u32 }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SceneP { pub id: String, pub nom: String }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Plage { pub de: u32, pub a: u32, #[serde(default)] pub genre: String, #[serde(default)] pub scene: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Compte { pub cle: String, pub q: u32 }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PoseP { pub cle: String, pub m: R3, pub t: F3, /// charnière complète : angle de pliage
    #[serde(default, skip_serializing_if = "Option::is_none")] pub pli: Option<f32>, /// pièce souple : départ, arrivée et directions aux deux bouts
    #[serde(default, skip_serializing_if = "Option::is_none")] pub courbe: Option<[F3; 4]> }
impl PoseP { pub fn new(cle: String, m: R3, t: F3) -> Self { Self { cle, m, t, pli: None, courbe: None } } }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EtapeP {
    pub n: u32, pub page: u32, pub zone: [u32; 4], #[serde(default)] pub cacher: Vec<[u32; 4]>, #[serde(default)] pub scene: String,
    #[serde(default)] pub pieces: Vec<Compte>, #[serde(default)] pub sous: Vec<Compte>, #[serde(default)] pub fleches: bool, #[serde(default)] pub note: String,
    /// angle, en points de la page entière, dans la zone
    #[serde(default)] pub vue: Option<Vue>, #[serde(default)] pub poses: Vec<PoseP>, #[serde(default)] pub choix: Vec<Vec<PoseP>>,
    #[serde(default)] pub valide: bool, #[serde(default)] pub doute: String, #[serde(default)] pub ecart: f32, /// relue par un autre agent, et combien de fois refusée
    #[serde(default)] pub relue: bool, #[serde(default)] pub refus: u8, /// numéro imprimé sur la page
    #[serde(default)] pub imprime: u32, /// emboîtement voulu, expliqué par le monteur
    #[serde(default)] pub normal: String, /// placements tentés ; 1 : comparée à la page depuis la validation, 2 : vue sous un autre tour
    #[serde(default)] pub essais: u8, #[serde(default)] pub vues: u8, #[serde(default)] pub monteur: String, /// contrôleurs qui l'ont trouvée bonne
    #[serde(default)] pub juges: Vec<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Projet {
    pub id: String, pub nom: String, #[serde(default)] pub auteur: String, pub pages: u32, pub cree: u64,
    #[serde(default)] pub plan: Vec<Plage>, #[serde(default)] pub scenes: Vec<SceneP>, #[serde(default)] pub pieces: Vec<PieceP>, #[serde(default)] pub etapes: Vec<EtapeP>,
    #[serde(default)] pub noir: Option<bool>, #[serde(default)] pub ech: Option<f32>, #[serde(default)] pub angles: Vec<(f32, f32)>, #[serde(default)] pub teintes: BTreeMap<String, F3>,
    #[serde(default)] pub journal: Vec<(u64, String)>, #[serde(default)] pub notice: String, #[serde(default)] pub avis: String, #[serde(default)] pub pages_lues: Vec<u32>, /// parties du travail finies (« lire:5-8 »)
    #[serde(default)] pub fait: Vec<String>, #[serde(default)] pub jetons: u64, #[serde(default)] pub a_installer: bool, /// version de la fabrication : une notice ancienne est refaite toute seule
    #[serde(default)] pub fab: u32, /// 2 : tout est lu et contrôlé par deux agents
    #[serde(default)] pub regles: u32, /// parts en cours : (part, agent, début)
    #[serde(default)] pub reserve: Vec<(String, String, u64)>, /// qui a fait quoi
    #[serde(default)] pub auteurs: BTreeMap<String, String>,
}
impl Projet {
    fn piece(&self, cle: &str) -> Option<&PieceP> { self.pieces.iter().find(|p| p.cle == cle) }
    pub fn etape(&self, n: u32) -> Res<&EtapeP> { self.etapes.iter().find(|e| e.n == n).ok_or_else(|| format!("L'étape {n} n'est pas notée. Utilise noter_etapes.")) }
    pub fn dire(&mut self, t: impl Into<String>) { self.journal.push((maintenant(), t.into())); let n = self.journal.len(); if n > 200 { self.journal.drain(..n - 200); } }
    /// Étapes à placer, dans un ordre où chaque sous-ensemble est fini avant de servir.
    pub fn scenes_en_ordre(&self) -> Vec<String> {
        fn va(p: &Projet, s: &str, o: &mut Vec<String>, pile: &mut Vec<String>) {
            if o.iter().any(|x| x == s) || pile.iter().any(|x| x == s) { return }
            pile.push(s.into());
            for e in p.etapes.iter().filter(|e| e.scene == s) { for q in &e.sous { va(p, &q.cle, o, pile) } }
            pile.pop();
            o.push(s.into())
        }
        let (mut o, mut pile) = (vec![], vec![]);
        for e in &self.etapes { va(self, &e.scene, &mut o, &mut pile) }
        o
    }
    pub fn depend(&self, scene: &str) -> Vec<String> { let mut v: Vec<String> = self.etapes.iter().filter(|e| e.scene == scene).flat_map(|e| e.sous.iter().map(|s| s.cle.clone())).collect(); v.sort(); v.dedup(); v }
}
pub fn maintenant() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

/// Réponse d'un outil : du texte et, s'il le faut, des images JPEG.
#[derive(Default)]
pub struct Reponse { pub texte: String, pub images: Vec<Vec<u8>> }
fn txt(t: impl Into<String>) -> Res<Reponse> { Ok(Reponse { texte: t.into(), images: vec![] }) }

pub struct Atelier { pub racine: PathBuf, pub projets: PathBuf, /// lancé par un logiciel d'IA : l'application installera elle-même la notice
    pub dehors: bool, formes: Mutex<Formes>, speciales: Mutex<HashMap<String, String>>, un: Mutex<()>, couleurs: Vec<(u32, String, String, F3)> }
pub fn verrou<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

impl Atelier {
    pub fn new(racine: PathBuf, b: Biblio) -> Self {
        let couleurs = serde_json::from_str::<Vec<(u32, String, String, u32)>>(COULEURS).unwrap_or_default().into_iter().map(|(k, n, h, _)| { let v = u32::from_str_radix(&h, 16).unwrap_or(0); (k, crate::noms::couleur(&n), n.replace('_', " "), [(v >> 16) as f32, (v >> 8 & 255) as f32, (v & 255) as f32]) }).collect();
        Self { projets: racine.join("projets"), dehors: false, racine, formes: Mutex::new(Formes::new(b)), speciales: Default::default(), un: Mutex::new(()), couleurs }
    }
    pub fn dossier(&self, id: &str) -> PathBuf { self.projets.join(id) }
    pub fn page(&self, id: &str, n: u32) -> PathBuf { self.dossier(id).join("p").join(format!("{n}.jpg")) }
    pub fn lire(&self, id: &str) -> Res<Projet> {
        if !id_valide(id) { return Err("Projet inconnu.".into()) }
        fs::read(self.dossier(id).join("projet.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or_else(|| "Projet inconnu.".into())
    }
    pub fn liste(&self) -> Vec<Projet> {
        let mut l: Vec<Projet> = fs::read_dir(&self.projets).into_iter().flatten().flatten().filter_map(|d| self.lire(d.file_name().to_str()?).ok()).collect();
        l.sort_by_key(|p| std::cmp::Reverse(p.cree));
        l
    }
    /// Change le projet sans écraser le travail des autres agents, même dans un autre programme.
    pub fn modifier<T>(&self, id: &str, f: impl FnOnce(&mut Projet) -> Res<T>) -> Res<T> {
        let _un = verrou(&self.un);
        if !id_valide(id) { return Err("Projet inconnu.".into()) }
        let v = self.dossier(id).join("verrou");
        let t0 = std::time::Instant::now();
        while fs::OpenOptions::new().write(true).create_new(true).open(&v).is_err() {
            // un verrou oublié par un programme arrêté
            let vieux = fs::metadata(&v).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).is_some_and(|d| d > Duration::from_secs(10));
            if vieux { let _ = fs::remove_file(&v); }
            if t0.elapsed() > Duration::from_secs(20) { return Err("Le projet est occupé. Réessaie.".into()) }
            std::thread::sleep(Duration::from_millis(15))
        }
        let r = (|| {
            let mut p = self.lire(id)?;
            let r = f(&mut p)?;
            let (d, tmp) = (self.dossier(id).join("projet.json"), self.dossier(id).join("projet.tmp"));
            fs::write(&tmp, serde_json::to_vec(&p).map_err(|e| e.to_string())?).and_then(|_| fs::rename(&tmp, &d)).map_err(|e| format!("Le projet n'est pas enregistré ({e})."))?;
            Ok(r)
        })();
        let _ = fs::remove_file(&v);
        r
    }
    pub fn creer(&self, nom: &str) -> Res<String> {
        let nom: String = nom.trim().chars().take(60).collect();
        let nom = if nom.is_empty() { "Ma notice".to_string() } else { nom };
        let id = format!("papier-{:x}", maintenant());
        fs::create_dir_all(self.dossier(&id).join("p")).map_err(|e| format!("Le projet ne peut pas être créé ({e})."))?;
        let p = Projet { id: id.clone(), nom, cree: maintenant(), regles: 2, ..Default::default() };
        fs::write(self.dossier(&id).join("projet.json"), serde_json::to_vec(&p).unwrap_or_default()).map_err(|e| e.to_string())?;
        Ok(id)
    }
    pub fn ajouter_page(&self, id: &str, n: u32, b: &[u8]) -> Res<()> {
        if !(1..=1500).contains(&n) || b.len() > 12 << 20 || !b.starts_with(&[0xff, 0xd8]) { return Err("Page refusée.".into()) }
        self.lire(id)?;
        fs::write(self.page(id, n), b).map_err(|e| format!("La page n'est pas enregistrée ({e})."))?;
        self.modifier(id, |p| { p.pages = p.pages.max(n); Ok(()) })
    }
    pub fn supprimer(&self, id: &str) -> Res<()> { self.lire(id)?; fs::remove_dir_all(self.dossier(id)).map_err(|e| format!("Le retrait n'a pas marché ({e}).")) }

    // ---------- images
    fn ouvrir_page(&self, p: &Projet, n: u32) -> Res<image::RgbImage> {
        if n == 0 || n > p.pages { return Err(format!("La page {n} n'existe pas. Il y a {} pages.", p.pages)) }
        Ok(image::ImageReader::open(self.page(&p.id, n)).and_then(|r| r.with_guessed_format()).map_err(|e| e.to_string())?.decode().map_err(|e| format!("La page {n} ne s'ouvre pas ({e})."))?.to_rgb8())
    }
    /// La zone du modèle, sans ce qu'il faut cacher. Rend l'image réduite et son facteur.
    fn zone(&self, p: &Projet, e: &EtapeP) -> Res<(Page, f32)> {
        let im = self.ouvrir_page(p, e.page)?;
        let (w, h) = (im.width(), im.height());
        let px = |z: &[u32; 4]| -> [u32; 4] { let a = |v: u32, t: u32| (v.min(1000) as u64 * t as u64 / 1000) as u32; [a(z[0], w), a(z[1], h), a(z[2], w), a(z[3], h)] };
        let z = px(&e.zone);
        if z[2] < z[0] + 24 || z[3] < z[1] + 24 { return Err(format!("La zone de l'étape {} est trop petite. Donne [gauche, haut, droite, bas] de 0 à 1000.", e.n)) }
        let mut c = image::imageops::crop_imm(&im, z[0], z[1], z[2] - z[0], z[3] - z[1]).to_image();
        if !e.cacher.is_empty() {
            let (f, _) = Page::new(&c, 200);
            let f = image::Rgb(f.fond.map(|x| x as u8));
            for q in &e.cacher { let q = px(q); for y in q[1].max(z[1])..q[3].min(z[3]) { for x in q[0].max(z[0])..q[2].min(z[2]) { c.put_pixel(x - z[0], y - z[1], f) } } }
        }
        let mut ox = (z[0], z[1]);
        // une zone trop large est resserrée autour du dessin
        let (g, k) = Page::new(&c, 300);
        let mut b = [g.w, g.h, 0, 0];
        for y in 0..g.h { let mut n = 0; for x in 0..g.w { if g.plein(y * g.w + x) { n += 1; if n > 1 { b[0] = b[0].min(x.saturating_sub(1)); b[2] = b[2].max(x + 1) } } } if n > 1 { b[1] = b[1].min(y); b[3] = b[3].max(y + 1) } }
        if b[2] > b[0] + 6 && b[3] > b[1] + 6 {
            let m = 6 + ((b[2] - b[0]).max(b[3] - b[1])) / 14;
            let (x0, y0) = ((b[0].saturating_sub(m) as f32 / k) as u32, (b[1].saturating_sub(m) as f32 / k) as u32);
            let (x1, y1) = ((((b[2] + m) as f32 / k) as u32).min(c.width()), (((b[3] + m) as f32 / k) as u32).min(c.height()));
            c = image::imageops::crop_imm(&c, x0, y0, x1 - x0, y1 - y0).to_image();
            ox = (ox.0 + x0, ox.1 + y0)
        }
        let (mut pg, k) = Page::new(&c, 560);
        for q in &e.cacher {
            let q = px(q);
            let f = |v: u32, o: u32, m: usize| ((v.saturating_sub(o) as f32 * k) as usize).min(m);
            for y in f(q[1], ox.1, pg.h)..f(q[3], ox.1, pg.h) { for x in f(q[0], ox.0, pg.w)..f(q[2], ox.0, pg.w) { let i = y * pg.w + x; pg.p[i] = 0.; pg.vide[i] = 0. } }
        }
        Ok((pg, k))
    }
    fn teinte(&self, p: &Projet, c: u32) -> [F3; 3] {
        let b = faces(self.couleurs.iter().find(|x| x.0 == c).map_or([160.; 3], |x| x.3));
        std::array::from_fn(|i| p.teintes.get(&format!("{c}/{i}")).copied().or_else(|| (0..3).find_map(|k| p.teintes.get(&format!("{c}/{k}")).copied())).unwrap_or(b[i]))
    }
    fn forme(&self, nom: &str) -> Res<std::sync::Arc<Forme>> { verrou(&self.formes).forme(nom.trim_end_matches(".dat")).ok_or_else(|| format!("La forme {nom} n'existe pas dans la bibliothèque. Utilise chercher_piece.")) }
    /// Nom de la forme à dessiner : la vraie pièce, ou la même pièce pliée ou courbée.
    fn special(&self, q: &PoseP, dessin: &str) -> String {
        if q.pli.is_none() && q.courbe.is_none() { return dessin.into() }
        let mut h = 0xcbf29ce484222325u64;
        for b in format!("{dessin}{:?}{:?}", q.pli, q.courbe).bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3) }
        let n = format!("{dessin}~{:08x}", h as u32);
        let cle = format!("{n}.dat");
        let mut f = verrou(&self.formes);
        if f.b.perso.contains_key(&cle) { return n }
        let mut c = verrou(&self.speciales);
        if !c.contains_key(&cle) {
            let t = match (&q.courbe, q.pli) { (Some(k), _) => crate::souple::courber(&mut f.b, dessin, k), (_, Some(a)) => crate::souple::plier(&mut f.b, dessin, a), _ => None };
            let Some(t) = t else { return dessin.into() };
            c.insert(cle.clone(), t);
        }
        f.b.perso.insert(cle.clone(), c[&cle].clone());
        n
    }
    fn posees(&self, p: &Projet, l: &[PoseP], prof: u8) -> Vec<Posee> {
        let mut o = vec![];
        for q in l {
            if let Some(s) = q.cle.strip_prefix('@') {
                if prof > 8 { continue }
                o.extend(self.scene(p, s, u32::MAX, prof + 1).into_iter().map(|r| Posee { m: mm(&q.m, &r.m), t: plus(mv(&q.m, r.t), q.t), ..r }))
            } else if let Some((f, c)) = p.piece(&q.cle).and_then(|k| Some((self.forme(&self.special(q, &k.dessin)).ok()?, k.couleur))) { o.push(Posee { f, m: q.m, t: q.t, c: self.teinte(p, c) }) }
        }
        o
    }
    /// Tout ce qui est monté dans une scène avant l'étape `avant`.
    fn scene(&self, p: &Projet, s: &str, avant: u32, prof: u8) -> Vec<Posee> { p.etapes.iter().filter(|e| e.scene == s && e.n < avant).flat_map(|e| self.posees(p, &e.poses, prof)).collect() }
    fn neuves(&self, p: &Projet, e: &EtapeP) -> Res<(Vec<Neuve>, Vec<String>)> {
        let (mut l, mut cles) = (vec![], vec![]);
        for c in &e.pieces {
            let k = p.piece(&c.cle).ok_or_else(|| format!("La pièce « {} » de l'étape {} n'est pas notée. Utilise noter_pieces.", c.cle, e.n))?;
            let f = self.forme(&k.dessin)?;
            for _ in 0..c.q.min(60) { l.push(Neuve::new(vec![Posee { f: f.clone(), m: I3, t: [0.; 3], c: self.teinte(p, k.couleur) }], cles.len())) }
            cles.push(c.cle.clone())
        }
        for c in &e.sous {
            let s = self.scene(p, &c.cle, u32::MAX, 0);
            if s.is_empty() { return Err(format!("Le sous-ensemble « {} » n'est pas encore monté : fais d'abord ses étapes.", c.cle)) }
            for _ in 0..c.q.min(20) { l.push(Neuve::new(s.clone(), cles.len())) }
            cles.push(format!("@{}", c.cle))
        }
        Ok((l, cles))
    }

    // ---------- placement automatique
    fn essais(&self, p: &Projet, e: &EtapeP, poses: &[u8]) -> (Vec<(f32, f32, u8)>, bool) {
        let mut o: Vec<(f32, f32, u8)> = vec![];
        let mut met = |t: f32, h: f32, d: u8| { let t = (t + 180.).rem_euclid(360.) - 180.; if !o.iter().any(|x| (x.0 - t).abs() < 0.5 && (x.1 - h).abs() < 0.5 && x.2 == d) { o.push((t, h, d)) } };
        // d'abord l'angle de l'étape d'avant, puis les angles connus de la notice
        if let Some(v) = p.etapes.iter().rev().find(|x| x.scene == e.scene && x.n < e.n && x.vue.is_some()).and_then(|x| x.vue) { met(v.tour, v.haut, v.pose) }
        let libre = p.angles.is_empty();
        let l: Vec<(f32, f32)> = if libre { [20., 30., 40.].iter().flat_map(|h| [30., 45., 60.].map(|t| (t, *h))).collect() } else { p.angles.clone() };
        for (t, h) in l { for &d in poses { for i in 0..4 { met(t + 90. * i as f32, h, d); met(-t + 90. * i as f32, h, d) } } }
        (o, libre)
    }
    fn chercher(&self, p: &Projet, n: u32) -> Res<(Vec<Solution>, Vec<String>, f32, Page, f32, bool)> {
        let e = p.etape(n)?;
        let (nv, cles) = self.neuves(p, e)?;
        let (pg, r) = self.zone(p, e)?;
        let (essais, mut libre) = self.essais(p, e, &[0, 1]);
        let base = self.scene(p, &e.scene, e.n, 0);
        let ech = p.ech.map(|x| x * r);
        let styles: Vec<bool> = p.noir.map_or(vec![false, true], |x| vec![x]);
        if !base.is_empty() {
            if base.len() > 40 { libre &= p.angles.is_empty() }
            let mut c = caler(&base, &pg, &essais, ech, !nv.is_empty(), libre, &styles).ok_or("La page est vide à cet endroit. Vérifie la zone.")?;
            // l'échelle connue ne convient pas : on la cherche
            if ech.is_some() && c.0 > 30. { if let Some(d) = caler(&base, &pg, &essais, None, !nv.is_empty(), libre, &styles) { if d.0 < c.0 - 1.5 { c = d } } }
            // le modèle est peut-être couché sur la page
            if c.0 > 30. { let (es, _) = self.essais(p, e, &[2, 3, 4, 5]); if let Some(d) = caler(&base, &pg, &es, ech, !nv.is_empty(), false, &styles) { if d.0 < c.0 - 2. { c = d } } }
            // feuillages, modèle coupé : l'image trompe. On garde l'angle de l'étape d'avant, seule la place change
            if c.0 > 27. { if let Some(av) = p.etapes.iter().rev().find(|x| x.scene == e.scene && x.n < e.n && x.vue.is_some() && x.ecart < 30.).and_then(|x| x.vue) {
                if let Some(d) = caler(&base, &pg, &[(av.tour, av.haut, av.pose)], ech, !nv.is_empty(), false, &styles) { if d.0 < c.0 + 3.5 { c = d } }
            } }
            if nv.is_empty() { return Ok((vec![Solution { poses: vec![], gain: 0., vue: c.1, err: c.0 }], cles, r, pg, c.0, false)) }
            let mut s = Solveur::new(&pg, c.1, &base);
            s.fleches = e.fleches;
            return Ok((s.placer(&base, &nv, 6), cles, r, pg, c.0, true))
        }
        // première étape d'une scène : la plus grande pièce donne l'angle
        if nv.is_empty() { return Err(format!("L'étape {n} n'a aucune pièce.")) }
        let vol = |x: &Neuve| x.l.iter().map(|p| (0..3).map(|i| (p.f.cmax[i] - p.f.cmin[i]).max(0.1)).product::<f32>()).sum::<f32>();
        let i = (0..nv.len()).max_by(|a, b| vol(&nv[*a]).total_cmp(&vol(&nv[*b]))).unwrap_or(0);
        let mut reste = nv.clone();
        let a = reste.remove(i);
        let mut hauts: Vec<R3> = vec![];
        for m in rots24() { let u = mv(&m, [0., 1., 0.]); if !hauts.iter().any(|h| pt(mv(h, [0., 1., 0.]), u) > 0.9) { hauts.push(m) } }
        let mut c: Vec<(f32, Vue, R3)> = vec![];
        for (k, m) in hauts.iter().enumerate() {
            let l = a.posee(m, [0.; 3]);
            // debout de préférence ; l'envers et les côtés seulement si c'est nettement mieux
            let es: Vec<_> = essais.iter().copied().filter(|x| x.2 == 0).collect();
            if let Some((e, v)) = caler(&l, &pg, &es, ech, !reste.is_empty(), libre, &styles) { c.push((e + if k == 0 { 0. } else { 3. }, v, *m)) }
        }
        c.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut o = vec![];
        let mut e0 = 99.;
        for (er, mut v, m) in c.into_iter().take(if reste.is_empty() { 4 } else { 2 }) {
            // le modèle commence au sol : le dessous de la première pièce est à y = 0
            let t0 = [0., -bornes(&a.posee(&m, [0.; 3])).0[1], 0.];
            let d = mv(&v.base(), t0);
            v.x -= d[0]; v.y -= d[1];
            let base = a.posee(&m, t0);
            e0 = er.min(e0);
            let moi = Pose { cle: a.cle, m, t: t0 };
            if reste.is_empty() { o.push(Solution { poses: vec![moi], gain: -er, vue: v, err: er }); continue }
            let mut s = Solveur::new(&pg, v, &base);
            s.fleches = e.fleches;
            for mut x in s.placer(&base, &reste, 5) { x.poses.insert(0, moi.clone()); o.push(x) }
        }
        o.sort_by(|a, b| a.err.total_cmp(&b.err));
        o.truncate(6);
        Ok((o, cles, r, pg, e0, true))
    }
    /// Garde ce que l'étape apprend sur la notice : angle, taille, couleurs.
    fn apprendre(&self, p: &mut Projet, n: u32, pg: &Page, r: f32) {
        let Ok(e) = p.etape(n).cloned() else { return };
        let Some(v) = e.vue else { return };
        if e.ecart > if e.valide && e.doute.is_empty() { 34. } else { 27. } { return }
        let v2 = Vue { ech: v.ech * r, x: v.x * r, y: v.y * r, ..v };
        let poses: Vec<PoseP> = p.etapes.iter().filter(|x| x.scene == e.scene && x.n <= n).flat_map(|x| x.poses.clone()).filter(|q| !q.cle.starts_with('@')).collect();
        let l = self.posees(p, &poses, 0);
        let c: Vec<usize> = poses.iter().filter_map(|q| p.piece(&q.cle)).map(|k| k.couleur as usize).collect();
        if l.len() != c.len() { return }
        for ((c, f), t) in teintes(&l, &c, &v2, pg) { if self.couleurs.iter().find(|x| x.0 == c as u32).is_some_and(|x| { let v = |c: F3| c.iter().copied().fold(0., f32::max) - c.iter().copied().fold(255., f32::min); ecart(x.3, t) < 60. && !(v(x.3) < 26. && v(t) > 26.) && (x.3[0] - t[0]).abs().max((x.3[1] - t[1]).abs()).max((x.3[2] - t[2]).abs()) < 75. }) { p.teintes.insert(format!("{c}/{f}"), t); } }
        p.noir.get_or_insert(v.noir);
        p.ech = Some(v.ech);
        let t = v.tour.rem_euclid(90.);
        if !p.angles.iter().any(|a| ((a.0 - t).abs() < 2. || (90. - a.0 - t).abs() < 2.) && (a.1 - v.haut).abs() < 2.) && p.angles.len() < 6 { p.angles.push((t, v.haut)) }
    }

    /// Page à gauche, dessins à droite, pièces nouvelles entourées de vert.
    fn comparer(&self, p: &Projet, e: &EtapeP, choix: &[Vec<PoseP>], pg: &Page, r: f32) -> Vec<u8> {
        let base = self.scene(p, &e.scene, e.n, 0);
        let v = e.vue.unwrap_or(Vue { tour: 30., haut: 30., pose: 0, ech: 20., x: pg.w as f32 / 2. / r, y: pg.h as f32 / 2. / r, noir: false });
        let v = Vue { ech: v.ech * r, x: v.x * r, y: v.y * r, ..v };
        let (w, h) = (pg.w as u32 + 8, pg.h as u32 + 26);
        let nb = 1 + choix.len() as u32;
        // en ligne ou en grille, selon ce qui laisse les dessins les plus grands
        let col = (1..=nb).min_by_key(|c| { let (a, b) = (w * c, h * nb.div_ceil(*c)); a.max(b * 6 / 5) }).unwrap_or(1);
        let mut t = Toile::new(w * col, h * nb.div_ceil(col));
        t.coller(&pg.c, pg.w, pg.h, 0, 22);
        t.texte(4, 4, "PAGE", 3, [200, 0, 0]);
        for (k, c) in choix.iter().enumerate() {
            let (x, y) = ((k as u32 + 1) % col * w, (k as u32 + 1) / col * h);
            let mut l = base.clone();
            l.extend(self.posees(p, c, 0));
            t.coller(&souligner(&dessiner(&l, &v, pg.fond, pg.w, pg.h), base.len() as i32), pg.w, pg.h, x, y + 22);
            t.texte(x + 4, y + 4, &if choix.len() > 1 { format!("{}", k + 1) } else { "DESSIN".into() }, 3, [0, 120, 0]);
        }
        t.jpeg(1560)
    }
    fn reperes(v: &Vue) -> String {
        let b = v.base();
        let d = |i: usize| { let (x, y) = (b[0][i], b[1][i]); let n = v.ech * 0.25; format!("{}{}", if y > n { "bas" } else if y < -n { "haut" } else { "" }, if x > n { "-droite" } else if x < -n { "-gauche" } else { "" }).trim_matches('-').to_string() };
        format!("Sur l'image : +x va vers {}, +z vers {}, +y (monter) vers {}.", d(0), d(2), d(1))
    }
    fn detail(&self, p: &Projet, e: &EtapeP) -> String {
        let mut o = String::new();
        for (i, q) in e.poses.iter().enumerate() {
            let l = self.posees(p, std::slice::from_ref(q), 0);
            let (a, b) = bornes(&l);
            let u = mv(&q.m, [0., 1., 0.]);
            let nom = p.piece(&q.cle).map(|k| k.nom.clone()).unwrap_or_default();
            o += &format!("\n  {}. {} {} : x {:.2}, z {:.2}, y {:.1} (dessous, en plaques), taille {:.1}×{:.1}×{:.1} plaques, dessus vers {}", i + 1, q.cle, nom, (a[0] + b[0]) / 2., (a[2] + b[2]) / 2., a[1] / 0.4, b[0] - a[0], b[2] - a[2], (b[1] - a[1]) / 0.4, sens_de(u));
        }
        o
    }
    pub(crate) fn controle(&self, p: &Projet, e: &EtapeP) -> Vec<String> {
        let mut o = vec![];
        for c in e.pieces.iter().map(|c| (c.cle.clone(), c.q)).chain(e.sous.iter().map(|c| (format!("@{}", c.cle), c.q))) {
            let n = e.poses.iter().filter(|x| x.cle == c.0).count() as u32;
            if n != c.1 { o.push(format!("{} : {n} placée(s) sur {}", c.0, c.1)) }
        }
        let base = self.scene(p, &e.scene, e.n, 0);
        let blocs: Vec<Vec<Posee>> = e.poses.iter().map(|q| self.posees(p, std::slice::from_ref(q), 0)).collect();
        for (i, b) in blocs.iter().enumerate() {
            let autres: Vec<Posee> = base.iter().chain(blocs.iter().enumerate().filter(|x| x.0 != i).flat_map(|x| x.1)).cloned().collect();
            let k = b.iter().map(|x| choc(x, &autres)).fold(0., f32::max);
            if k > 0.12 && !(k < 0.75 && emboite(b, &autres)) { o.push(format!("{} (n° {}) entre dans une autre pièce ({:.0} %)", e.poses[i].cle, i + 1, k * 100.)) }
            if !autres.is_empty() && !b.iter().any(|x| touche(x, &autres)) { o.push(format!("{} (n° {}) ne touche rien", e.poses[i].cle, i + 1)) }
        }
        o
    }
}
/// Axe dans un trou, pince sur une barre, charnière : se recouvrir un peu est normal.
fn emboite(b: &[Posee], autres: &[Posee]) -> bool {
    let mobile = |p: &Posee| { let d = p.f.desc.to_lowercase(); ["clip", "hinge", "axle", "pin", "bar", "handle", "flexible", "horn", "tail", "arm", "flower", "leaves", "plant"].iter().any(|m| d.split(|c: char| !c.is_alphanumeric()).any(|w| w == *m)) };
    b.iter().any(|x| { let (c, d) = boite(x); let v = autres.iter().filter(|p| { let (e, f) = boite(p); (0..3).all(|i| f[i] > c[i] && e[i] < d[i]) && choc(x, std::slice::from_ref(p)) > 0.02 }).collect::<Vec<_>>(); !v.is_empty() && (mobile(x) || v.iter().all(|p| mobile(p))) })
}
fn bornes(l: &[Posee]) -> (F3, F3) { l.iter().map(boite).reduce(|a, b| (std::array::from_fn(|i| a.0[i].min(b.0[i])), std::array::from_fn(|i| a.1[i].max(b.1[i])))).unwrap_or(([0.; 3], [0.; 3])) }
const SENS: [(&str, F3); 6] = [("haut", [0., 1., 0.]), ("bas", [0., -1., 0.]), ("+x", [1., 0., 0.]), ("-x", [-1., 0., 0.]), ("+z", [0., 0., 1.]), ("-z", [0., 0., -1.])];
fn sens_de(u: F3) -> &'static str { SENS.iter().find(|s| pt(s.1, u) > 0.97).map_or("un biais", |s| s.0) }
/// Rotation : le dessus de la pièce regarde `sens`, puis elle tourne de `tour` degrés autour de cette direction.
pub fn orienter(sens: &str, tour: f32, bascule: f32) -> Res<R3> {
    let u = SENS.iter().find(|s| s.0 == sens).ok_or("sens doit être : haut, bas, +x, -x, +z ou -z")?.1;
    // x de la pièce : +x du modèle si possible
    let x = if u[0].abs() > 0.5 { [0., 0., if u[0] > 0. { -1. } else { 1. }] } else { [1., 0., 0.] };
    let z = cx(x, u);
    let r: R3 = std::array::from_fn(|i| [x[i], u[i], z[i]]);
    let (a, b) = (tour.to_radians(), bascule.to_radians());
    let ry = [[a.cos(), 0., a.sin()], [0., 1., 0.], [-a.sin(), 0., a.cos()]];
    let rx = [[1., 0., 0.], [0., b.cos(), -b.sin()], [0., b.sin(), b.cos()]];
    Ok(mm(&mm(&r, &ry), &rx).map(|l| l.map(|x| (x * 1e5).round() / 1e5)))
}
fn souligner(im: &Image, base: i32) -> Vec<F3> {
    let mut c = im.c.clone();
    let neuf = |i: usize| im.id[i] >= base;
    for y in 2..im.h.max(4) - 2 { for x in 2..im.w.max(4) - 2 {
        let i = y * im.w + x;
        if i + 2 * im.w >= c.len() { continue }
        if neuf(i) && [i - 1, i + 1, i - im.w, i + im.w, i - 2, i + 2, i - 2 * im.w, i + 2 * im.w].iter().any(|j| !neuf(*j)) { c[i] = [0., 190., 60.] }
    } }
    c
}

/// Petite feuille de dessin, avec des chiffres et des lettres simples.
struct Toile { im: image::RgbImage }
impl Toile {
    fn new(w: u32, h: u32) -> Self { Self { im: image::RgbImage::from_pixel(w.max(8), h.max(8), image::Rgb([255; 3])) } }
    fn coller(&mut self, c: &[F3], w: usize, h: usize, x0: u32, y0: u32) { for y in 0..h { for x in 0..w { let (a, b) = (x as u32 + x0, y as u32 + y0); if a < self.im.width() && b < self.im.height() { self.im.put_pixel(a, b, image::Rgb(c[y * w + x].map(|v| v.clamp(0., 255.) as u8))) } } } }
    fn trait_(&mut self, x: u32, y: u32, w: u32, h: u32, c: [u8; 3]) { for b in y..(y + h).min(self.im.height()) { for a in x..(x + w).min(self.im.width()) { self.im.put_pixel(a, b, image::Rgb(c)) } } }
    fn texte(&mut self, x: u32, y: u32, t: &str, k: u32, c: [u8; 3]) {
        for (i, l) in t.chars().enumerate() {
            let g: u16 = match l.to_ascii_uppercase() { '0' => 0o75557, '1' => 0o26227, '2' => 0o71747, '3' => 0o71717, '4' => 0o55711, '5' => 0o74717, '6' => 0o74757, '7' => 0o71111, '8' => 0o75757, '9' => 0o75717, 'P' => 0o75744, 'A' => 0o75755, 'G' => 0o74557, 'E' => 0o74647, 'D' => 0o65556, 'S' => 0o74717, 'I' => 0o72227, 'N' => 0o65555, '-' => 0o00700, _ => 0 };
            for b in 0..15 { if g >> (14 - b) & 1 == 1 { self.trait_(x + (i as u32 * 4 + b % 3) * k, y + b / 3 * k, k, k, c) } }
        }
    }
    fn jpeg(self, max: u32) -> Vec<u8> { jpeg(&self.im, max) }
}
pub fn jpeg(im: &image::RgbImage, max: u32) -> Vec<u8> {
    let k = max as f32 / im.width().max(im.height()) as f32;
    let r;
    let im = if k < 1. { r = image::imageops::resize(im, ((im.width() as f32 * k) as u32).max(1), ((im.height() as f32 * k) as u32).max(1), image::imageops::FilterType::Triangle); &r } else { im };
    let mut o = vec![];
    let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut o, 86).encode_image(im);
    o
}

// ---------- outils
pub(crate) fn n32(a: &Value, k: &str) -> Res<u32> { a[k].as_u64().or_else(|| a[k].as_f64().map(|x| x as u64)).or_else(|| a[k].as_str()?.parse().ok()).map(|x| x as u32).ok_or_else(|| format!("Il manque « {k} » (un nombre).")) }
fn liste<T: for<'a> Deserialize<'a>>(a: &Value, k: &str) -> Res<Vec<T>> {
    // certaines IA envoient la liste sous forme de texte
    let v = match &a[k] { Value::String(s) => serde_json::from_str(s).unwrap_or(Value::Null), v => v.clone() };
    serde_json::from_value(v).map_err(|e| format!("« {k} » n'est pas au bon format : {e}"))
}
fn sans_accent(t: &str) -> String { t.to_lowercase().chars().map(|c| match c { 'à' | 'â' => 'a', 'é' | 'è' | 'ê' | 'ë' => 'e', 'î' | 'ï' => 'i', 'ô' => 'o', 'ù' | 'û' => 'u', 'ç' => 'c', '×' => 'x', c => c }).collect() }

#[derive(Deserialize)]
struct EtapeRecue { n: u32, page: u32, #[serde(default)] zone: Vec<f32>, #[serde(default)] cacher: Vec<Vec<f32>>, #[serde(default)] scene: String, #[serde(default)] pieces: Vec<Compte>, #[serde(default)] sous: Vec<Compte>, #[serde(default)] fleches: bool, #[serde(default)] note: String, #[serde(default)] imprime: u32 }
#[derive(Deserialize)]
struct PoseRecue { cle: String, #[serde(default)] x: f32, #[serde(default)] z: f32, #[serde(default)] y: f32, #[serde(default)] tour: f32, #[serde(default)] sens: String, #[serde(default)] bascule: f32,
    #[serde(default)] rotation: Vec<f32>, #[serde(default)] pivot: Vec<f32>, #[serde(default)] pli: Option<f32>, #[serde(default)] courbe: Option<CourbeRecue> }
#[derive(Deserialize)]
struct CourbeRecue { de: Vec<f32>, a: Vec<f32>, #[serde(default)] dir_de: Vec<f32>, #[serde(default)] dir_a: Vec<f32> }
fn trois(v: &[f32]) -> Option<F3> { (v.len() == 3 && v.iter().all(|x| x.is_finite() && x.abs() < 1e4)).then(|| [v[0], v[1], v[2]]) }
/// Rotation libre autour des trois axes du modèle : x, puis y, puis z, en degrés.
pub fn libre(r: F3) -> R3 {
    let [a, b, c] = r.map(|x| x.to_radians());
    let rx = [[1., 0., 0.], [0., a.cos(), -a.sin()], [0., a.sin(), a.cos()]];
    let ry = [[b.cos(), 0., b.sin()], [0., 1., 0.], [-b.sin(), 0., b.cos()]];
    let rz = [[c.cos(), -c.sin(), 0.], [c.sin(), c.cos(), 0.], [0., 0., 1.]];
    mm(&rz, &mm(&ry, &rx))
}

pub const REFUS_MAX: u8 = 4;
/// Augmente quand l'application fabrique mieux les notices (2 : sens des animations).
pub const FABRICATION: u32 = 2;
/// On ne monte pas une page lue par un seul agent : une pièce mal lue coûte beaucoup plus cher après.
fn lue_deux_fois(p: &Projet, e: &EtapeP) -> Res<()> { if p.strict() && e.poses.is_empty() && !p.page_confirmee(e.page) { Err(format!("La page {} n'a été lue que par un agent. Un autre agent doit la confirmer avec confirmer_page ; appelle prochaine_part.", e.page)) } else { Ok(()) } }
impl Atelier {
    pub fn outil(&self, id: &str, nom: &str, a: &Value) -> Res<Reponse> {
        match nom {
            "lire_projet" => self.o_projet(id, a["partie"].as_str().unwrap_or("resume")),
            "voir_pages" => self.o_pages(id, a),
            "voir_page" => self.o_page(id, a),
            "chercher_piece" => self.o_chercher(a),
            "lister_couleurs" => txt(self.couleurs.iter().map(|c| format!("{} = {} ({})", c.0, c.1, c.2)).collect::<Vec<_>>().join("\n")),
            "noter_plan" => {
                let (pl, sc): (Vec<Plage>, Vec<SceneP>) = (liste(a, "pages")?, liste(a, "scenes")?);
                self.modifier(id, |p| {
                    let perdues = Projet::pages_hors_plan(&pl, p.pages);
                    if p.strict() && !perdues.is_empty() { return Err(format!("Pages absentes du plan : {perdues:?}. Regarde-les et mets chaque page dans un groupe (« autre » si rien ne se construit).")) }
                    if p.strict() && !pl.iter().any(|x| x.genre == "montage") { return Err("Aucune page de montage dans le plan.".into()) }
                    for x in &pl { if x.de == 0 || x.a < x.de || x.a > p.pages { return Err(format!("Pages {} à {} : il y a {} pages.", x.de, x.a, p.pages)) } }
                    p.plan = pl;
                    for s in sc { let s = SceneP { id: propre_id(&s.id), nom: s.nom.chars().take(60).collect() }; match p.scenes.iter_mut().find(|x| x.id == s.id) { Some(x) => *x = s, None => p.scenes.push(s) } }
                    if let Some(x) = a["auteur"].as_str() { p.auteur = x.chars().take(60).collect() }
                    p.dire("Le plan de la notice est fait.");
                    Ok(())
                })?;
                txt("Plan noté.")
            }
            "noter_pieces" => self.o_pieces(id, a),
            "noter_etapes" => self.o_etapes(id, a),
            "page_sans_etape" => { let n = n32(a, "page")?; self.modifier(id, |p| { p.fait.push(format!("vide:{n}")); Ok(()) })?; txt(format!("Page {n} : rien à monter.")) }
            "prochaine_part" => self.o_part(id, a),
            "part_finie" => self.o_part_finie(id, a),
            "confirmer_page" => self.o_confirmer(id, a),
            "supprimer_etape" => { let n = n32(a, "n")?; self.modifier(id, |p| { p.etapes.retain(|e| e.n != n); Ok(()) })?; txt(format!("Étape {n} supprimée.")) }
            "proposer" => self.o_proposer(id, n32(a, "etape")?),
            "choisir" => {
                let (n, k) = (n32(a, "etape")?, n32(a, "numero")? as usize);
                self.modifier(id, |p| { let e = p.etapes.iter_mut().find(|e| e.n == n).ok_or("Étape inconnue.")?; e.poses = e.choix.get(k.wrapping_sub(1)).ok_or("Cette proposition n'existe pas.")?.clone(); e.valide = false; e.essais = e.essais.saturating_add(1); Ok(()) })?;
                self.montrer(id, n, "")
            }
            "placer" => self.o_placer(id, a),
            "voir_etape" => self.o_voir(id, a),
            "valider" => {
                let (n, d) = (n32(a, "etape")?, a["doute"].as_str().unwrap_or("").chars().take(200).collect::<String>());
                let p = self.lire(id)?;
                let e = p.etape(n)?;
                if e.poses.is_empty() && !(e.pieces.is_empty() && e.sous.is_empty()) { return Err("Rien n'est placé à cette étape. Utilise proposer ou placer.".into()) }
                let normal: String = a["normal"].as_str().unwrap_or("").trim().chars().take(200).collect();
                let (moi, force) = (parts::nom_agent(a), a["force"] == true);
                let mut pb = self.controle(&p, e);
                if p.strict() && !force {
                    // une pièce absente n'est jamais un simple doute
                    let manque: Vec<&String> = pb.iter().filter(|x| x.contains("placée(s) sur")).collect();
                    if !manque.is_empty() && (d.is_empty() || e.essais < 3) { return Err(format!("Le compte n'est pas bon : {}. Place toutes les pièces, ou corrige la liste avec noter_etapes si elle est mal lue.", manque.iter().map(|x| x.as_str()).collect::<Vec<_>>().join(" ; "))) }
                    if !d.is_empty() && e.essais < 3 { return Err(format!("Un doute se règle avant de valider ({} essai(s) sur 3). Agrandis la page, regarde les 2 ou 3 pages suivantes, essaie une autre place avec placer et compare avec voir_etape. Si une pièce entre dans une autre parce que c'est voulu (axe dans un trou, pince sur une barre), écris-le dans « normal » au lieu de « doute ».", e.essais)) }
                }
                if !normal.is_empty() { pb.retain(|x| !x.contains("entre dans une autre")) }
                if !pb.is_empty() && d.is_empty() { return Err(format!("Pas encore : {}. Corrige, ou valide en écrivant le problème dans « doute ».", pb.join(" ; "))) }
                // une correction peut déranger ce qui est posé dessus : ces étapes repassent aussi
                let suite: Vec<(u32, String)> = if p.strict() && e.refus > 0 { p.etapes.iter().filter(|x| x.scene == e.scene && x.n > n && x.valide && x.doute.is_empty() && x.normal.is_empty()).filter_map(|x| { let l = self.controle(&p, x); (!l.is_empty()).then(|| (x.n, format!("L'étape {n} a été corrigée ; maintenant : {}", l.join(" ; ")).chars().take(300).collect())) }).collect() } else { vec![] };
                // l'étape validée apprend ses couleurs au reste
                let z = self.zone(&p, e).ok();
                self.modifier(id, |p| {
                    { let e = p.etapes.iter_mut().find(|e| e.n == n).ok_or("Étape inconnue.")?; e.valide = true; e.relue = false; e.choix.clear(); e.doute = d.clone(); e.normal = normal.clone(); e.vues = 0; e.juges.clear(); if !moi.is_empty() { e.monteur = moi.clone() } }
                    for (m, t) in &suite { if let Some(e) = p.etapes.iter_mut().find(|e| e.n == *m) { e.valide = false; e.relue = false; e.doute = t.clone() } }
                    if let Some((pg, r)) = &z { self.apprendre(p, n, pg, *r) }
                    let g = p.etape(n)?.page;
                    p.dire(if d.is_empty() { format!("Page {g} : étape montée.") } else { format!("Page {g} : étape montée, à relire ({d}).") });
                    Ok(())
                })?;
                txt(format!("Étape {n} validée.{}", if suite.is_empty() { String::new() } else { format!(" À revoir ensuite, car cette correction les touche : {}.", suite.iter().map(|x| x.0.to_string()).collect::<Vec<_>>().join(", ")) }))
            }
            "juger" => {
                let (n, bon, pb) = (n32(a, "etape")?, a["bon"].as_bool().ok_or("Il manque « bon » (vrai ou faux).")?, a["probleme"].as_str().unwrap_or("").chars().take(300).collect::<String>());
                if !bon && pb.is_empty() { return Err("Écris le problème, pour que le monteur puisse corriger.".into()) }
                let moi = parts::nom_agent(a);
                let (dur, attendu, strict) = { let p = self.lire(id)?; let e = p.etape(n)?; (p.strict() && self.difficile(&p, e), e.pieces.iter().chain(&e.sous).map(|c| c.q).sum::<u32>(), p.strict()) };
                if strict && bon {
                    let k = n32(a, "compte").map_err(|_| "Il manque « compte » : le nombre de pièces ajoutées que TU comptes sur la page, sous-ensembles compris.")?;
                    if k != attendu && pb.is_empty() { return Err(format!("Tu comptes {k} pièce(s) sur la page, mais ce n'est pas ce que dit l'étape. Agrandis la petite liste avec voir_page et recompte. Si l'étape est fausse : bon = faux. Si l'écart est normal (charnière notée en deux moitiés…), explique-le dans « probleme ».")) }
                }
                let suite = self.modifier(id, |p| {
                    let e = p.etapes.iter_mut().find(|e| e.n == n).ok_or("Étape inconnue.")?;
                    if !e.valide { return Err("Cette étape n'est pas encore montée.".into()) }
                    if strict && !moi.is_empty() && e.monteur == moi { return Err("Tu as monté cette étape : un autre agent doit la juger.".into()) }
                    if bon && strict {
                        if e.vues & 1 == 0 { return Err("Regarde d'abord cette étape à côté de la page : voir_etape sans angle.".into()) }
                        if dur && e.vues & 2 == 0 { return Err("Étape difficile : regarde-la aussi sous un autre angle (voir_etape avec « tour ») avant de juger.".into()) }
                        if !moi.is_empty() && e.juges.contains(&moi) { return Err("Tu as déjà jugé cette étape : le second avis vient d'un autre agent.".into()) }
                        e.juges.push(moi.clone());
                        if dur && e.juges.len() < 2 { e.vues = 0; return Ok("Bon, un premier avis. Cette étape est difficile : un second contrôleur doit aussi la juger. Passe à la suivante.") }
                    }
                    if bon { e.relue = true; return Ok("Étape relue : bonne.") }
                    e.refus += 1;
                    // quatre corrections, dont deux par un expert, puis on garde la dernière : jamais de boucle sans fin
                    if e.refus > REFUS_MAX { e.relue = true; e.doute = pb; return Ok("Étape gardée ainsi : déjà corrigée plusieurs fois. Le détail est noté.") }
                    e.valide = false; e.relue = false; e.essais = 0; e.juges.clear(); e.doute = pb;
                    Ok("Étape renvoyée au monteur : il doit la corriger, puis un autre agent la relit.")
                })?;
                txt(suite)
            }
            "verifier" => self.o_verifier(id, a),
            "terminer" => {
                let p = self.lire(id)?;
                let l: Vec<String> = p.etapes.iter().filter(|e| !e.valide || !e.relue).map(|e| format!("{}{}", e.n, if e.valide { "" } else { " (à monter)" })).collect();
                if !l.is_empty() && p.notice.is_empty() { return Err(format!("Pas encore : {} étape(s) doivent être relues par un agent différent du monteur, avec voir_etape puis juger. Ne demande rien à la personne. Étapes : {}{}", l.len(), l.iter().take(80).cloned().collect::<Vec<_>>().join(", "), if l.len() > 80 { "…" } else { "" })) }
                if p.strict() && p.notice.is_empty() {
                    let l: Vec<&str> = consignes::REGARDS.iter().filter(|r| !p.est_fait(&format!("final:{}", r.0))).map(|r| r.1).collect();
                    if !l.is_empty() { return Err(format!("Pas encore : il reste les contrôles finals ({}). Appelle prochaine_part.", l.join(", "))) }
                    let l = self.pertes(&p);
                    if !l.is_empty() && a["ecarts"].as_str().unwrap_or("").trim().chars().count() < 15 { return Err(format!("Pas encore : il manque quelque chose.\n- {}\nRetrouve chaque point sur les pages et corrige. Si, après avoir regardé, la notice elle-même est ainsi (pièces de rechange, page sans étape), rappelle terminer en l'expliquant dans « ecarts ».", l.iter().take(40).cloned().collect::<Vec<_>>().join("\n- "))) }
                }
                let (n, avis) = self.terminer(id)?; txt(format!("La notice 3D « {n} » est installée dans l'application. {avis}")) }
            _ => Err(format!("L'outil {nom} n'existe pas.")),
        }
    }
    fn o_projet(&self, id: &str, partie: &str) -> Res<Reponse> {
        let p = self.lire(id)?;
        let mut t = format!("« {} », {} pages.\n", p.nom, p.pages);
        let etape = |e: &EtapeP| format!("- {} (page {}, {}) : {} pièce(s){} — {}\n", e.n, e.page, e.scene, e.pieces.iter().map(|c| c.q).sum::<u32>(), if e.sous.is_empty() { String::new() } else { format!(" + {}", e.sous.iter().map(|s| format!("{}×{}", s.q, s.cle)).collect::<Vec<_>>().join(", ")) }, Self::avancement(e));
        if matches!(partie, "resume" | "tout") {
            if p.plan.is_empty() { t += "Plan : pas encore fait (noter_plan).\n" } else { t += "Plan :\n"; for x in &p.plan { t += &format!("- pages {} à {} : {} {}\n", x.de, x.a, x.genre, x.scene) } }
            let sans: Vec<u32> = p.plan.iter().filter(|x| x.genre == "montage").flat_map(|x| x.de..=x.a).filter(|n| p.strict() && !p.page_confirmee(*n)).collect();
            if !sans.is_empty() { t += &format!("Pages sans seconde lecture : {} ({}{}).\n", sans.len(), sans.iter().take(20).map(|n| n.to_string()).collect::<Vec<_>>().join(", "), if sans.len() > 20 { "…" } else { "" }) }
            if !p.reserve.is_empty() { t += &format!("Parts en cours : {}.\n", p.reserve.iter().map(|r| format!("{} ({})", r.0, r.1)).collect::<Vec<_>>().join(", ")) }
            t += &format!("Pièces notées : {} (partie « pieces » pour la liste).\nÉtapes notées : {}.\n", p.pieces.len(), p.etapes.len());
            // par scène, dans l'ordre à suivre : de quoi donner chaque scène à un agent sans oubli
            t += "Scènes, dans l'ordre conseillé (à monter / à relire / finies) :\n";
            for s in p.scenes_en_ordre() {
                let l: Vec<&EtapeP> = p.etapes.iter().filter(|e| e.scene == s).collect();
                let (a, b) = (l.iter().filter(|e| !e.valide).count(), l.iter().filter(|e| e.valide && !e.relue).count());
                t += &format!("- {s} « {} » : {a} / {b} / {}\n", p.scenes.iter().find(|x| x.id == s).map_or("", |x| &x.nom), l.len() - a - b)
            }
        }
        if matches!(partie, "pieces" | "tout") { t += &format!("Pièces notées ({}) :\n", p.pieces.len()); for k in &p.pieces { t += &format!("- {} = {} « {} », couleur {}{}\n", k.cle, k.dessin, k.nom, self.nom_couleur(k.couleur), if k.total > 0 { format!(", {} en tout", k.total) } else { String::new() }) } }
        if matches!(partie, "etapes" | "tout") { t += "Étapes :\n"; for e in &p.etapes { t += &etape(e) } }
        if matches!(partie, "resume" | "reste") {
            let l: Vec<&EtapeP> = p.etapes.iter().filter(|e| !e.valide || !e.relue).collect();
            t += &format!("Étapes restantes : {}\n", l.len());
            for e in l.iter().take(if partie == "reste" { usize::MAX } else { 40 }) { t += &etape(e) }
            if partie == "resume" && l.len() > 40 { t += "… (partie « reste » pour la suite)\n" }
        }
        if !p.notice.is_empty() { t += "La notice 3D est déjà installée ; terminer la remplace." }
        txt(t)
    }
    fn avancement(e: &EtapeP) -> String {
        let a = if e.poses.is_empty() && !(e.pieces.is_empty() && e.sous.is_empty()) { "à monter" } else if !e.valide { if e.refus > 0 { "à corriger" } else { "à valider" } } else if !e.relue { "à relire par un autre agent" } else { "finie" };
        if e.doute.is_empty() { a.into() } else { format!("{a} ; note : {}", e.doute) }
    }
    fn nom_couleur(&self, c: u32) -> String { self.couleurs.iter().find(|x| x.0 == c).map_or(format!("{c}"), |x| format!("{c} {}", x.1)) }
    fn o_pages(&self, id: &str, a: &Value) -> Res<Reponse> {
        let p = self.lire(id)?;
        let (de, fin) = (n32(a, "de").unwrap_or(1).max(1), n32(a, "a").unwrap_or(12).min(p.pages));
        if fin < de { return Err(format!("Il y a {} pages.", p.pages)) }
        let fin = fin.min(de + 11);
        let l: Vec<u32> = (de..=fin).collect();
        let v: Vec<Option<image::RgbImage>> = paralleles(&l, |n| self.ouvrir_page(&p, *n).ok().map(|i| { let k = 380. / i.width().max(i.height()) as f32; image::imageops::thumbnail(&i, ((i.width() as f32 * k) as u32).max(1), ((i.height() as f32 * k) as u32).max(1)) }));
        let mut t = Toile::new(4 * 390, (l.len() as u32).div_ceil(4) * 410);
        for (i, im) in v.iter().enumerate() {
            let (x, y) = (i as u32 % 4 * 390, i as u32 / 4 * 410);
            t.texte(x + 4, y + 6, &format!("PAGE {}", l[i]), 3, [200, 0, 0]);
            if let Some(im) = im { image::imageops::replace(&mut t.im, im, x as i64 + 4, y as i64 + 26) }
        }
        Ok(Reponse { texte: format!("Pages {de} à {fin} sur {}.", p.pages), images: vec![t.jpeg(1560)] })
    }
    fn o_page(&self, id: &str, a: &Value) -> Res<Reponse> {
        let p = self.lire(id)?;
        let n = n32(a, "page")?;
        let im = self.ouvrir_page(&p, n)?;
        let z: Vec<f32> = liste(a, "zone").unwrap_or_default();
        let z = if z.len() == 4 && z[2] > z[0] + 5. && z[3] > z[1] + 5. { [z[0], z[1], z[2], z[3]].map(|x| x.clamp(0., 1000.)) } else { [0., 0., 1000., 1000.] };
        let (w, h) = (im.width() as f32 / 1000., im.height() as f32 / 1000.);
        let c = image::imageops::crop_imm(&im, (z[0] * w) as u32, (z[1] * h) as u32, (((z[2] - z[0]) * w) as u32).max(8), (((z[3] - z[1]) * h) as u32).max(8)).to_image();
        let k = 1500. / c.width().max(c.height()) as f32;
        let c = image::imageops::resize(&c, ((c.width() as f32 * k.min(3.)) as u32).max(8), ((c.height() as f32 * k.min(3.)) as u32).max(8), image::imageops::FilterType::Triangle);
        // règle graduée : l'IA lit les coordonnées au lieu de les deviner
        let (g, ht) = (44, 20);
        let mut t = Toile::new(c.width() + g, c.height() + ht);
        image::imageops::replace(&mut t.im, &c, g as i64, ht as i64);
        let pas = if z[2] - z[0] > 500. || z[3] - z[1] > 500. { 100 } else if (z[2] - z[0]).max(z[3] - z[1]) > 200. { 50 } else { 20 };
        for v in (0..=1000u32).step_by(pas) {
            let (x, y) = (((v as f32 - z[0]) / (z[2] - z[0]) * c.width() as f32) as i64 + g as i64, ((v as f32 - z[1]) / (z[3] - z[1]) * c.height() as f32) as i64 + ht as i64);
            if v as f32 >= z[0] && v as f32 <= z[2] { t.texte((x as u32).min(t.im.width() - 34), 3, &v.to_string(), 2, [200, 0, 0]); for q in (ht..t.im.height()).step_by(6) { t.trait_(x as u32, q, 1, 2, [230, 60, 60]) } }
            if v as f32 >= z[1] && v as f32 <= z[3] { t.texte(3, (y as u32).min(t.im.height() - 12), &v.to_string(), 2, [200, 0, 0]); for q in (g..t.im.width()).step_by(6) { t.trait_(q, y as u32, 2, 1, [230, 60, 60]) } }
        }
        let _ = self.modifier(id, |p| { if !p.pages_lues.contains(&n) { p.pages_lues.push(n) } Ok(()) });
        Ok(Reponse { texte: format!("Page {n}. Les chiffres rouges sont les coordonnées de la page, de 0 à 1000."), images: vec![t.jpeg(1560)] })
    }
    fn o_chercher(&self, a: &Value) -> Res<Reponse> {
        let q = sans_accent(a["texte"].as_str().unwrap_or(""));
        let mots: Vec<&str> = q.split(|c: char| !c.is_alphanumeric() && c != '.').filter(|m| !m.is_empty()).collect();
        if mots.is_empty() { return Err("Donne un texte : numéro de pièce ou mots anglais LDraw, par exemple « plate 2 x 4 ».".into()) }
        let officielle = self.reference(q.trim().split('-').next().unwrap_or(""));
        let mut f = verrou(&self.formes);
        let mut l: Vec<(i32, String, String)> = f.b.catalogue().filter_map(|(n, d)| {
            let num = n.trim_end_matches(".dat");
            if officielle.as_deref() == Some(num) { return Some((-200, num.into(), d.into())) }
            if q.trim() == num { return Some((-100, num.into(), d.into())) }
            let t = d.to_lowercase();
            let tm: Vec<&str> = t.split_whitespace().collect();
            // tous les mots, les nombres exactement et dans l'ordre
            let mut i = 0;
            let ordre = mots.iter().filter(|m| m.parse::<f32>().is_ok()).all(|m| match tm[i..].iter().position(|x| x == m) { Some(k) => { i += k + 1; true } None => false });
            let ok = !(mots.len() == 1 && officielle.is_some()) && ordre && mots.iter().all(|m| *m == "x" || m.parse::<f32>().is_ok() || t.contains(m));
            ok.then(|| (tm.len() as i32 + if tm.first() == mots.first() { 0 } else { 3 } + if num.contains('p') || t.contains("pattern") || t.contains("sticker") { 20 } else { 0 } + if t.contains("needs work") || t.starts_with('=') || t.contains("obsolete") { 8 } else { 0 }, num.to_string(), d.to_string()))
        }).collect();
        l.sort();
        let total = l.len();
        l.truncate(12);
        if l.is_empty() { return Err(format!("Rien pour « {q} ». Essaie moins de mots, en anglais : brick, plate, tile, slope, wedge, technic, bracket, hinge, wheel… avec la taille « 1 x 2 ».")) }
        let mut t = Toile::new(4 * 260, (l.len() as u32).div_ceil(4) * 230);
        let mut s = format!("{total} résultat(s). Compare avec l'image ; le numéro est celui à noter dans « dessin ».\n");
        for (i, (_, n, d)) in l.iter().enumerate() {
            let (x, y) = (i as u32 % 4 * 260, i as u32 / 4 * 230);
            s += &format!("{}. {n} : {d}\n", i + 1);
            t.texte(x + 6, y + 6, &format!("{}", i + 1), 3, [200, 0, 0]);
            if let Some(fo) = f.forme(n) {
                let p = [Posee { f: fo, m: I3, t: [0.; 3], c: faces([205., 165., 60.]) }];
                let v = Vue { tour: 30., haut: 30., pose: 0, ech: 1., x: 0., y: 0., noir: false };
                let c = cadre(&p, &v);
                let k = (230. / (c.2 - c.0)).min(190. / (c.3 - c.1)).min(60.);
                let v = Vue { ech: k, x: 125. - (c.0 + c.2) / 2. * k, y: 100. - (c.1 + c.3) / 2. * k, ..v };
                t.coller(&dessiner(&p, &v, [255.; 3], 250, 200).c, 250, 200, x + 5, y + 26);
            }
        }
        Ok(Reponse { texte: s, images: vec![t.jpeg(1200)] })
    }
    /// Forme officielle d'une référence imprimée (numéro LEGO, BrickLink ou LDraw), si elle est connue.
    fn reference(&self, r: &str) -> Option<String> {
        let r = r.trim().trim_end_matches(".dat").to_lowercase();
        if r.is_empty() || !r.chars().all(|c| c.is_ascii_alphanumeric()) { return None }
        let r = ALIAS.iter().find(|a| a.0 == r).map_or(r, |a| a.1.to_string());
        verrou(&self.formes).b.trouver(&format!("{r}.dat")).map(|n| n.trim_end_matches(".dat").to_string())
    }
    fn o_pieces(&self, id: &str, a: &Value) -> Res<Reponse> {
        #[derive(Deserialize)]
        struct R { #[serde(default)] cle: String, #[serde(default)] reference: Value, #[serde(default)] dessin: Value, couleur: Value, #[serde(default)] nom: String, #[serde(default)] total: u32, #[serde(default)] approche: bool }
        let l: Vec<R> = liste(a, "pieces")?;
        let (mut bon, mut faux) = (vec![], vec![]);
        let mot = |v: &Value| match v { Value::String(s) => s.trim().trim_end_matches(".dat").to_lowercase(), Value::Null => String::new(), v => v.to_string() };
        for r in l {
            let c = match &r.couleur { Value::Number(n) => n.as_u64().map(|x| x as u32), Value::String(s) => s.trim().parse().ok().or_else(|| { let q = sans_accent(s); self.couleurs.iter().find(|c| sans_accent(&c.1) == q || c.2.to_lowercase() == q).map(|c| c.0) }), _ => None }.filter(|c| self.couleurs.iter().any(|x| x.0 == *c));
            let (mut rf, mut d) = (mot(&r.reference), mot(&r.dessin));
            let cle0: String = r.cle.trim().trim_start_matches('@').chars().take(40).collect();
            if rf.is_empty() { rf = cle0.split('-').next().unwrap_or("").to_lowercase() }
            let nom_cle = if cle0.is_empty() { rf.clone() } else { cle0.clone() };
            let Some(c) = c else { faux.push(format!("{nom_cle} : couleur inconnue, vois lister_couleurs")); continue };
            let officielle = self.reference(&rf);
            if d.is_empty() { match &officielle { Some(o) => d = o.clone(), None => { faux.push(format!("{nom_cle} : la référence n'est pas dans la bibliothèque. Trouve la vraie forme avec chercher_piece et donne-la dans « dessin »")); continue } } }
            if let Some(x) = self.reference(&d) { d = x }
            // la référence imprimée décide : jamais une forme « à peu près »
            if let Some(o) = &officielle { if *o != d && !r.approche { faux.push(format!("{nom_cle} : la référence {rf} est la forme {o}, pas {d}. Note {o} ; mets « approche » à vrai seulement si l'image de la notice montre clairement une autre pièce")); continue } }
            match self.forme(&d) {
                Ok(f) => {
                    let cle = if cle0.is_empty() { format!("{rf}-{c}") } else { cle0 };
                    let nom = if r.nom.is_empty() { crate::noms::nommer(&f.desc, &d).0 } else { r.nom.chars().take(60).collect() };
                    bon.push(PieceP { cle, dessin: d, couleur: c, nom, total: r.total })
                }
                Err(e) => faux.push(format!("{nom_cle} : {e}")),
            }
        }
        let n = bon.len();
        let refaire = self.modifier(id, |p| {
            let mut refaire = vec![];
            for k in bon {
                match p.pieces.iter_mut().find(|x| x.cle == k.cle) {
                    Some(x) => {
                        // forme corrigée après coup : toutes les étapes qui l'utilisent sont à revoir
                        if x.dessin != k.dessin { for e in p.etapes.iter_mut().filter(|e| e.pieces.iter().any(|c| c.cle == k.cle) && !e.poses.is_empty()) { e.valide = false; e.relue = false; e.doute = format!("La forme de {} a été corrigée : revois sa place.", k.cle); refaire.push(e.n) } }
                        // une nouvelle quantité lue remplace l'ancienne, même plus petite
                        let t = if k.total > 0 { k.total } else { x.total };
                        *x = PieceP { total: t, ..k }
                    }
                    None => p.pieces.push(k),
                }
            }
            if n > 0 { p.dire(format!("{n} pièces reconnues.")) }
            Ok(refaire)
        })?;
        let mut t = format!("{n} pièce(s) notée(s).{}", if faux.is_empty() { String::new() } else { format!(" À corriger : {}", faux.join(" ; ")) });
        if !refaire.is_empty() { t += &format!(" Étapes à revoir, car une forme a changé : {refaire:?}.") }
        if n == 0 && !faux.is_empty() { Err(t) } else { txt(t) }
    }
    fn o_etapes(&self, id: &str, a: &Value) -> Res<Reponse> {
        let moi = parts::nom_agent(a);
        let l: Vec<EtapeRecue> = liste(a, "etapes")?;
        let n = l.len();
        let mut avis = vec![];
        self.modifier(id, |p| {
            for r in l {
                let z4 = |z: &[f32]| -> Option<[u32; 4]> { (z.len() == 4 && z[2] > z[0] && z[3] > z[1]).then(|| [z[0], z[1], z[2], z[3]].map(|x| x.clamp(0., 1000.) as u32)) };
                let Some(zone) = z4(&r.zone) else { avis.push(format!("étape {} : zone à donner, [gauche, haut, droite, bas] de 0 à 1000", r.n)); continue };
                if r.page == 0 || r.page > p.pages || r.n == 0 || r.n > 200_000 { avis.push(format!("étape {} : page {} impossible", r.n, r.page)); continue }
                let scene = if r.scene.trim().is_empty() { PRINCIPAL.to_string() } else { propre_id(&r.scene) };
                if !p.scenes.iter().any(|s| s.id == scene) { p.scenes.push(SceneP { nom: if scene == PRINCIPAL { "Modèle principal".into() } else { r.scene.clone() }, id: scene.clone() }) }
                for c in &r.pieces { if p.piece(&c.cle).is_none() { avis.push(format!("étape {} : la pièce « {} » n'est pas encore notée (noter_pieces)", r.n, c.cle)) } }
                let sous: Vec<Compte> = r.sous.iter().map(|c| Compte { cle: propre_id(&c.cle), q: c.q.max(1) }).filter(|c| c.cle != scene).collect();
                let mut e = EtapeP { n: r.n, page: r.page, zone, cacher: r.cacher.iter().filter_map(|z| z4(z)).collect(), scene, pieces: r.pieces.into_iter().filter(|c| c.q > 0).collect(), sous, fleches: r.fleches, imprime: r.imprime, note: r.note.chars().take(300).collect(), ..Default::default() };
                if !moi.is_empty() { p.auteurs.entry(format!("page:{}", e.page)).or_insert_with(|| moi.clone()); }
                p.fait.retain(|f| *f != format!("vide:{}", e.page));
                match p.etapes.iter_mut().find(|x| x.n == e.n) {
                    Some(x) => {
                        if e.imprime == 0 { e.imprime = x.imprime }
                        e.refus = x.refus;
                        let meme = |a: &[Compte], b: &[Compte]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.cle == b.cle && a.q == b.q);
                        if meme(&x.pieces, &e.pieces) && meme(&x.sous, &e.sous) && x.scene == e.scene { e.poses = x.poses.clone(); if x.zone == e.zone && x.page == e.page { e.vue = x.vue } }
                        *x = e
                    }
                    None => p.etapes.push(e),
                }
            }
            p.etapes.sort_by_key(|e| e.n);
            p.dire(format!("{} étapes lues.", p.etapes.len()));
            Ok(())
        })?;
        avis.sort(); avis.dedup();
        txt(format!("{n} étape(s) reçue(s).{}", if avis.is_empty() { String::new() } else { format!(" À compléter : {}", avis.join(" ; ")) }))
    }
    fn o_proposer(&self, id: &str, n: u32) -> Res<Reponse> {
        let p = self.lire(id)?;
        let e = p.etape(n)?;
        if let Some(x) = p.etapes.iter().find(|x| x.scene == e.scene && x.n < n && x.poses.is_empty() && !x.pieces.is_empty() && !x.valide) { return Err(format!("Fais d'abord l'étape {} de cette scène.", x.n)) }
        lue_deux_fois(&p, e)?;
        let (sol, cles, r, pg, cal, _) = self.chercher(&p, n)?;
        if sol.is_empty() { return Err("Aucune place trouvée. Utilise placer.".into()) }
        // des dessins vraiment différents, avec le même angle
        let v = sol[0].vue;
        let base = self.scene(&p, &e.scene, n, 0);
        let (mut choix, mut vues): (Vec<Vec<PoseP>>, Vec<Image>) = (vec![], vec![]);
        for s in sol.iter().filter(|s| s.vue == v) {
            let c: Vec<PoseP> = s.poses.iter().map(|q| PoseP::new(cles[q.cle].clone(), q.m, q.t)).collect();
            let mut l = base.clone();
            l.extend(self.posees(&p, &c, 0));
            let im = dessiner(&l, &v, pg.fond, pg.w, pg.h);
            let plein = im.id.iter().filter(|x| **x >= 0).count();
            if vues.iter().any(|a| (0..a.c.len()).filter(|i| ecart(a.c[*i], im.c[*i]) > 12.).count() * 300 < plein) { continue }
            choix.push(c); vues.push(im);
            if choix.len() == 4 { break }
        }
        let gap = if sol.len() > 1 { sol[1].err - sol[0].err } else { 9. };
        let mal = sol[0].err;
        self.modifier(id, |p| { let e = p.etapes.iter_mut().find(|e| e.n == n).ok_or("Étape inconnue.")?; e.poses = choix[0].clone(); e.choix = choix.clone(); e.valide = false; e.vue = Some(Vue { ech: v.ech / r, x: v.x / r, y: v.y / r, ..v }); e.ecart = mal; Ok(()) })?;
        let mut t = format!("Écart avec la page : {mal:.0} (bien sous 25, mauvais au-dessus de 38). ");
        if cal > 40. { t += "L'angle de la page est mal trouvé : la zone ou les étapes d'avant sont peut-être fausses. " }
        if choix.len() > 1 { t += &format!("{} propositions, la 1 est retenue{}. Regarde bien où sont les pièces entourées de vert, puis choisir, placer ou valider.", choix.len(), if gap < 0.6 { ", mais elles sont presque à égalité" } else { "" }) } else { t += "Une seule proposition, retenue. Compare, puis placer ou valider." }
        self.montrer(id, n, &t)
    }
    /// Image de comparaison + description de ce qui est placé.
    fn montrer(&self, id: &str, n: u32, debut: &str) -> Res<Reponse> {
        let p = self.lire(id)?;
        let e = p.etape(n)?;
        let (pg, r) = self.zone(&p, e)?;
        let choix = if e.choix.len() > 1 && !debut.is_empty() { e.choix.clone() } else { vec![e.poses.clone()] };
        let im = if choix.len() > 2 { self.comparer(&p, e, &choix[..choix.len().min(4)], &pg, r) } else { self.comparer(&p, e, &choix, &pg, r) };
        let pb = self.controle(&p, e);
        // repères : place occupée et dernières pièces montées
        let av: Vec<&PoseP> = p.etapes.iter().filter(|x| x.scene == e.scene && x.n < n).flat_map(|x| &x.poses).collect();
        let dedans = if av.is_empty() { "Rien n'est monté avant : tu choisis le repère, par exemple la première pièce en x 0, z 0, y 0.".to_string() } else {
            let (a, b) = bornes(&self.scene(&p, &e.scene, n, 0));
            let l = EtapeP { poses: av.iter().rev().take(12).rev().map(|x| (*x).clone()).collect(), ..Default::default() };
            format!("Déjà monté : x de {:.1} à {:.1}, z de {:.1} à {:.1}, y de {:.1} à {:.1} plaques. Dernières pièces montées avant :{}", a[0], b[0], a[2], b[2], a[1] / 0.4, b[1] / 0.4, self.detail(&p, &l).replace("\n  ", "\n  avant "))
        };
        Ok(Reponse { texte: format!("{debut}\nÉtape {n} ({}). {} Les mesures sont sans les tenons.\n{dedans}\nPièces placées à cette étape :{}{}", e.scene, e.vue.as_ref().map(Self::reperes).unwrap_or_default(), self.detail(&p, e), if pb.is_empty() { String::new() } else { format!("\nProblèmes : {}", pb.join(" ; ")) }), images: vec![im] })
    }
    fn o_placer(&self, id: &str, a: &Value) -> Res<Reponse> {
        let n = n32(a, "etape")?;
        let l: Vec<PoseRecue> = liste(a, "poses")?;
        let garder: Vec<usize> = liste(a, "garder").unwrap_or_default();
        let p = self.lire(id)?;
        let e = p.etape(n)?;
        lue_deux_fois(&p, e)?;
        let mut poses: Vec<PoseP> = garder.iter().filter_map(|i| e.poses.get(i.wrapping_sub(1)).cloned()).collect();
        for q in &l {
            let cle = if p.scenes.iter().any(|s| s.id == q.cle) && p.piece(&q.cle).is_none() { format!("@{}", q.cle) } else { q.cle.clone() };
            if !cle.starts_with('@') && p.piece(&cle).is_none() { return Err(format!("La pièce « {cle} » n'est pas notée.")) }
            let m = orienter(if q.sens.is_empty() { "haut" } else { &q.sens }, q.tour, q.bascule)?;
            let desc = p.piece(&cle).and_then(|k| self.forme(&k.dessin).ok().map(|f| (k.dessin.clone(), f.desc.clone())));
            if let Some(c) = &q.courbe {
                let (Some(a), Some(b)) = (trois(&c.de), trois(&c.a)) else { return Err("courbe : « de » et « a » sont [x, y en plaques, z].".into()) };
                if !desc.as_ref().is_some_and(|d| crate::souple::souple(&d.1)) { return Err(format!("{cle} n'est pas une pièce souple : elle ne se courbe pas.")) }
                let h = |v: F3| [v[0], v[1] * 0.4, v[2]];
                poses.push(PoseP { courbe: Some([h(a), h(b), trois(&c.dir_de).unwrap_or([0.; 3]), trois(&c.dir_a).unwrap_or([0.; 3])]), ..PoseP::new(cle, I3, [0.; 3]) });
                continue
            }
            if q.pli.is_some() && !desc.as_ref().is_some_and(|d| crate::souple::pliable(&d.0)) { return Err(format!("{cle} ne se plie pas en une fois : place ses deux moitiés, avec « rotation » et « pivot ».")) }
            let nue = PoseP { pli: q.pli, ..PoseP::new(cle, m, [0.; 3]) };
            let b = bornes(&self.posees(&p, std::slice::from_ref(&nue), 0));
            let mut o = PoseP { t: [q.x - (b.0[0] + b.1[0]) / 2., q.y * 0.4 - b.0[1], q.z - (b.0[2] + b.1[2]) / 2.], ..nue };
            if !q.rotation.is_empty() {
                let r = libre(trois(&q.rotation).ok_or("rotation : trois angles [x, y, z] en degrés.")?);
                // sans pivot, la pièce tourne sur son centre
                let c = if q.pivot.is_empty() { [q.x, q.y * 0.4 + (b.1[1] - b.0[1]) / 2., q.z] } else { let v = trois(&q.pivot).ok_or("pivot : [x, y en plaques, z].")?; [v[0], v[1] * 0.4, v[2]] };
                o.t = plus(mv(&r, moins(o.t, c)), c);
                o.m = mm(&r, &o.m);
            }
            poses.push(o)
        }
        // l'angle, s'il manque, se cherche avec ces pièces
        let mut p2 = p.clone();
        let (pg, r) = self.zone(&p, e)?;
        { let e = p2.etapes.iter_mut().find(|x| x.n == n).unwrap(); e.poses = poses.clone(); }
        let e2 = p2.etape(n)?;
        let mut l = self.scene(&p2, &e2.scene, n, 0);
        l.extend(self.posees(&p2, &poses, 0));
        let essai = || { let (es, libre) = self.essais(&p, e, &[0, 1]); caler(&l, &pg, &es, p.ech.map(|x| x * r), false, libre, &p.noir.map_or(vec![false, true], |x| vec![x])) };
        let impose = trois(&liste::<f32>(a, "angle").unwrap_or_default().into_iter().chain([0.]).take(3).collect::<Vec<f32>>());
        let mut vue = e2.vue.map(|v| { let v = Vue { ech: v.ech * r, x: v.x * r, y: v.y * r, ..v }; (mesurer(&l, &v, &pg, false), v) });
        // angle inconnu ou peu crédible : on le cherche avec les pièces données
        let seule = !p.etapes.iter().any(|x| x.scene == e.scene && x.n < n && !x.poses.is_empty());
if let Some(v) = impose { if let Some(x) = caler(&l, &pg, &[(v[0], v[1].abs().clamp(12., 80.), (v[1] < 0.) as u8)], p.ech.map(|x| x * r), false, false, &p.noir.map_or(vec![false, true], |x| vec![x])) { vue = Some(x) } }
        else if vue.is_none_or(|v| v.0 > if seule { 15. } else { 36. }) { if let Some(x) = essai() { if vue.is_none_or(|v| x.0 < v.0) { vue = Some(x) } } }
        self.modifier(id, |p| { let e = p.etapes.iter_mut().find(|e| e.n == n).ok_or("Étape inconnue.")?; e.poses = poses; e.choix.clear(); e.valide = false; e.essais = e.essais.saturating_add(1); if let Some((k, v)) = vue { e.ecart = k; e.vue = Some(Vue { ech: v.ech / r, x: v.x / r, y: v.y / r, ..v }) } Ok(()) })?;
        let mut x = self.montrer(id, n, "")?;
        if let Some((k, _)) = vue { x.texte = format!("Écart avec la page : {k:.0}.{}", x.texte) }
        Ok(x)
    }
    fn o_voir(&self, id: &str, a: &Value) -> Res<Reponse> {
        let n = n32(a, "etape")?;
        let (t, h) = (a["tour"].as_f64(), a["haut"].as_f64());
        let vu = if t.is_none() && h.is_none() { 1 } else { 2 };
        if self.lire(id)?.etape(n)?.vues & vu == 0 { self.modifier(id, |p| { if let Some(e) = p.etapes.iter_mut().find(|e| e.n == n) { e.vues |= vu } Ok(()) })? }
        if t.is_none() && h.is_none() { return self.montrer(id, n, "") }
        let p = self.lire(id)?;
        let e = p.etape(n)?;
        let base = self.scene(&p, &e.scene, n, 0);
        let mut l = base.clone();
        l.extend(self.posees(&p, &e.poses, 0));
        if l.is_empty() { return Err("Rien n'est monté.".into()) }
        let h = h.unwrap_or(30.) as f32;
        let v = Vue { tour: t.unwrap_or(30.) as f32, haut: h.abs().clamp(1., 89.), pose: (h < 0.) as u8, ech: 1., x: 0., y: 0., noir: false };
        let c = cadre(&l, &v);
        let k = (860. / (c.2 - c.0)).min(660. / (c.3 - c.1)).min(90.);
        let v = Vue { ech: k, x: 450. - (c.0 + c.2) / 2. * k, y: 350. - (c.1 + c.3) / 2. * k, ..v };
        let mut to = Toile::new(900, 700);
        to.coller(&souligner(&dessiner(&l, &v, [235., 238., 242.], 900, 700), base.len() as i32), 900, 700, 0, 0);
        Ok(Reponse { texte: format!("Étape {n} vue de {} / {h}. {}{}", v.tour, Self::reperes(&v), self.detail(&p, e)), images: vec![to.jpeg(900)] })
    }
    /// Problèmes triés : (genre, texte). Genres : montage, chocs, quantites, relecture, notes.
    pub fn tries(&self, p: &Projet) -> Vec<(&'static str, String)> {
        let mut l: Vec<(&'static str, String)> = self.problemes(p).into_iter().map(|x| (if x.contains("dans les étapes,") { "quantites" } else if x.contains("entre dans une autre") || x.contains("ne touche rien") { "chocs" } else if x.contains(" : doute «") { "notes" } else { "montage" }, x)).collect();
        l.extend(p.etapes.iter().filter(|e| e.valide && !e.relue).map(|e| ("relecture", format!("étape {} : à relire par un agent différent du monteur", e.n))));
        l
    }
    pub fn problemes(&self, p: &Projet) -> Vec<String> {
        let mut o = vec![];
        if p.etapes.is_empty() { o.push("aucune étape notée".into()) }
        for x in p.plan.iter().filter(|x| x.genre == "montage") { for n in x.de..=x.a { if !p.etapes.iter().any(|e| e.page == n) && !p.fait.iter().any(|f| *f == format!("vide:{n}")) { o.push(format!("page {n} : aucune étape notée")) } } }
        for e in &p.etapes {
            if e.poses.is_empty() && !(e.pieces.is_empty() && e.sous.is_empty()) { o.push(format!("étape {} : rien n'est placé", e.n)); continue }
            if !e.valide { o.push(format!("étape {} : pas validée", e.n)) }
            if !e.doute.is_empty() { o.push(format!("étape {} : doute « {} »", e.n, e.doute)) }
            else { for x in self.controle(p, e).into_iter().filter(|x| e.normal.is_empty() || !x.contains("entre dans une autre")) { o.push(format!("étape {} : {x}", e.n)) } }
            for c in &e.sous { if !p.etapes.iter().any(|x| x.scene == c.cle) { o.push(format!("étape {} : le sous-ensemble {} n'a pas d'étapes", e.n, c.cle)) } }
        }
        for s in &p.scenes { if s.id != PRINCIPAL && p.etapes.iter().any(|e| e.scene == s.id) && !p.etapes.iter().any(|e| e.sous.iter().any(|x| x.cle == s.id)) { o.push(format!("le sous-ensemble {} n'est utilisé dans aucune étape", s.id)) } }
        // total de la liste des pièces, si la notice en a une
        let fois = |s: &str| -> u32 { fn f(p: &Projet, s: &str, d: u8) -> u32 { if s == PRINCIPAL || d > 8 { return 1 } p.etapes.iter().map(|e| e.sous.iter().filter(|x| x.cle == s).map(|x| x.q).sum::<u32>() * if e.sous.iter().any(|x| x.cle == s) { f(p, &e.scene, d + 1) } else { 0 }).sum::<u32>() } f(p, s, 0) };
        let f: HashMap<&str, u32> = p.scenes.iter().map(|s| (s.id.as_str(), fois(&s.id))).collect();
        let mut comptes: Vec<(&PieceP, u32)> = vec![];
        for k in p.pieces.iter().filter(|k| k.total > 0) { let q: u32 = p.etapes.iter().map(|e| e.pieces.iter().filter(|c| c.cle == k.cle).map(|c| c.q).sum::<u32>() * f.get(e.scene.as_str()).copied().unwrap_or(1).max(1)).sum(); comptes.push((k, q)) }
        for (k, q) in comptes.iter().filter(|(k, q)| *q != k.total) {
            // même forme, autre couleur, écart inverse : presque toujours une confusion
            let d = *q as i64 - k.total as i64;
            let frere = comptes.iter().find(|(x, r)| x.cle != k.cle && x.dessin == k.dessin && (*r as i64 - x.total as i64) * d < 0).map_or(String::new(), |(x, _)| format!(" ; sans doute confondue avec {}", x.cle));
            let ou = p.etapes.iter().filter(|e| e.pieces.iter().any(|c| c.cle == k.cle)).map(|e| e.n.to_string()).take(12).collect::<Vec<_>>().join(", ");
            o.push(format!("{} « {} » : {q} dans les étapes, {} dans la liste{frere}{}", k.cle, k.nom, k.total, if ou.is_empty() { String::new() } else { format!(" (étapes {ou})") }))
        }
        if p.strict() {
            // une pièce montée mais absente de l'inventaire : référence ou couleur mal lue
            if comptes.len() > 3 { for k in p.pieces.iter().filter(|k| k.total == 0) { let l: Vec<String> = p.etapes.iter().filter(|e| e.pieces.iter().any(|c| c.cle == k.cle)).map(|e| e.n.to_string()).take(8).collect(); if !l.is_empty() { o.push(format!("{} « {} » : des pièces dans les étapes, 0 dans la liste (étapes {})", k.cle, k.nom, l.join(", "))) } } }
            for e in &p.etapes { for c in &e.pieces { if p.piece(&c.cle).is_none() { o.push(format!("étape {} : la pièce {} n'est pas notée", e.n, c.cle)) } } }
            o.extend(p.numeros_perdus())
        }
        o
    }
    fn o_verifier(&self, id: &str, a: &Value) -> Res<Reponse> {
        let p = self.lire(id)?;
        let (genre, page) = (a["genre"].as_str().unwrap_or(""), n32(a, "suite").unwrap_or(1).max(1) as usize);
        let l = self.tries(&p);
        let n = |g: &str| l.iter().filter(|x| x.0 == g).count();
        let mut t = format!("À monter ou compléter : {} ; chocs : {} ; quantités fausses : {} ; à relire par un autre agent : {} ; notes : {}.\n", n("montage"), n("chocs"), n("quantites"), n("relecture"), n("notes"));
        let v: Vec<&String> = l.iter().filter(|x| if genre.is_empty() { x.0 != "notes" && x.0 != "relecture" } else { x.0 == genre }).map(|x| &x.1).collect();
        if v.is_empty() { t += if l.is_empty() { "Tout est en ordre." } else { "Rien d'autre à corriger ici. Demande un « genre » pour le détail." } } else {
            let pages = v.len().div_ceil(50);
            t += &format!("Liste {} sur {pages} :\n- {}", page.min(pages), v.iter().skip((page.min(pages) - 1) * 50).take(50).map(|x| x.as_str()).collect::<Vec<_>>().join("\n- "));
            if page < pages { t += &format!("\nSuite : verifier avec suite = {}.", page + 1) }
        }
        let mut images = vec![];
        if let Some(e) = p.etapes.iter().rev().find(|e| e.scene == PRINCIPAL && !e.poses.is_empty()) { if let Ok(r) = self.o_voir(id, &json!({ "etape": e.n, "tour": 30, "haut": 25 })) { images = r.images; t += "\nVoici le modèle fini." } }
        Ok(Reponse { texte: t, images })
    }
    /// Le modèle au format LDraw, avec ses étapes et l'angle de chaque page.
    pub fn mpd(&self, p: &Projet) -> String {
        let mut o = String::new();
        let mut speciales: Vec<String> = vec![];
        let mut ids: Vec<&str> = p.scenes.iter().map(|s| s.id.as_str()).filter(|s| p.etapes.iter().any(|e| e.scene == *s && !e.poses.is_empty())).collect();
        ids.sort_by_key(|s| *s != PRINCIPAL);
        let noms: HashMap<&str, String> = p.scenes.iter().map(|s| (s.id.as_str(), format!("{}.ldr", s.nom.replace(['/', '\\'], " ").trim()))).collect();
        // deux scènes du même nom ne doivent pas se mélanger
        let nom = |s: &str| -> String { let n = noms.get(s).cloned().unwrap_or_else(|| format!("{s}.ldr")); if noms.values().filter(|x| x.to_lowercase() == n.to_lowercase()).count() > 1 { format!("{} ({s}).ldr", n.trim_end_matches(".ldr")) } else { n } };
        for s in ids {
            o += &format!("0 FILE {}\n0 {}\n0 Author: {}\n", nom(s), nom(s), if p.auteur.is_empty() { "inconnu" } else { &p.auteur });
            for e in p.etapes.iter().filter(|e| e.scene == s && !e.poses.is_empty()) {
                for q in &e.poses {
                    let (c, f) = match q.cle.strip_prefix('@') { Some(x) => ("16".to_string(), nom(x)), None => match p.piece(&q.cle) { Some(k) => { let f = format!("{}.dat", self.special(q, &k.dessin)); if q.pli.is_some() || q.courbe.is_some() { speciales.push(f.clone()) } (k.couleur.to_string(), f) } None => continue } };
                    let s = |i: usize| if i == 0 { 1. } else { -1. };
                    let r = |x: f32, k: f32| (x * k).round() / k + 0.;
                    o += &format!("1 {c} {} {} {}", r(q.t[0] * 20., 1e3), r(-q.t[1] * 20., 1e3), r(-q.t[2] * 20., 1e3));
                    for i in 0..3 { for j in 0..3 { o += &format!(" {}", r(q.m[i][j] * s(i) * s(j), 1e5)) } }
                    o += &format!(" {f}\n")
                }
                match e.vue { Some(v) if v.pose > 1 => { o += &format!("0 !VUE {} {:.1} {:.1}\n0 STEP\n", v.pose, v.tour, v.haut) } Some(v) => o += &format!("0 ROTSTEP {:.1} {:.1} 0 ABS\n", if v.pose == 1 { v.haut - 180. } else { v.haut }, -v.tour), None => o += "0 STEP\n" }
            }
        }
        speciales.sort(); speciales.dedup();
        let c = verrou(&self.speciales);
        for n in speciales { if let Some(t) = c.get(&n) { o += &format!("0 FILE {n}\n{t}\n") } }
        o
    }
    pub fn terminer(&self, id: &str) -> Res<(String, String)> {
        let p = self.lire(id)?;
        if !p.etapes.iter().any(|e| e.scene == PRINCIPAL && !e.poses.is_empty()) { return Err("Aucune étape du modèle principal n'est montée (scène « principal »).".into()) }
        let t = self.mpd(&p);
        let _ = fs::write(self.dossier(id).join("modele.mpd"), &t);
        let mut f = verrou(&self.formes);
        let n = ldraw::convertir(t.as_bytes(), &p.nom, &mut f.b, COULEURS)?;
        drop(f);
        let reste = self.problemes(&p);
        if self.dehors {
            self.modifier(id, |p| { p.a_installer = true; Ok(()) })?;
            return Ok((p.nom, format!("Elle apparaît dans l'application dès qu'elle est ouverte. {}", n.avis)))
        }
        let d = Donnees::ouvrir(self.racine.clone())?;
        let nid = d.installer_modele(&p.nom, &n, maintenant())?;
        self.modifier(id, |p| { p.notice = nid; p.a_installer = false; p.fab = FABRICATION; p.avis = reste.iter().take(40).cloned().collect::<Vec<_>>().join("\n"); p.dire("La notice 3D est prête."); Ok(()) })?;
        Ok((p.nom, n.avis))
    }
}
fn propre_id(s: &str) -> String { let t: String = sans_accent(s.trim().trim_start_matches('@')).chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect(); let t = t.trim_matches('-').chars().take(40).collect::<String>(); if t.is_empty() || t == "modele-principal" { PRINCIPAL.into() } else { t } }
/// Dossier partagé avec les logiciels d'IA. Sous Windows, Claude tourne dans un espace à part où AppData est une copie : on utilise le dossier personnel.
pub fn partage(racine: &Path) -> PathBuf {
    if cfg!(windows) { if let Some(p) = std::env::var_os("USERPROFILE") { return PathBuf::from(p).join("Mes notices 3D") } }
    racine.into()
}
/// Dossier des données, sans passer par la fenêtre (pour MCP).
pub fn racine() -> Option<PathBuf> {
    let v = |k: &str| std::env::var_os(k).filter(|x| !x.is_empty()).map(PathBuf::from);
    let b = if cfg!(windows) { v("APPDATA")? } else if cfg!(target_os = "macos") { v("HOME")?.join("Library/Application Support") } else { v("XDG_DATA_HOME").or_else(|| Some(v("HOME")?.join(".local/share")))? };
    Some(b.join("fr.notices3d.bureau"))
}
pub fn biblio(f: &Path) -> Res<Biblio> { fs::read(f).ok().and_then(Biblio::lire).ok_or_else(|| "La bibliothèque de pièces est introuvable. Réinstallez l'application.".into()) }

/// Description des outils (nom, but, paramètres), commune à l'API et à MCP.
pub fn outils() -> Vec<(&'static str, &'static str, Value)> {
    let o = |p: Value, r: Value| json!({ "type": "object", "properties": p, "required": r });
    let z = || json!({ "type": "array", "items": { "type": "number" }, "description": "[gauche, haut, droite, bas] de 0 à 1000 sur la page entière" });
    let e = || json!({ "type": "integer", "description": "numéro de l'étape" });
    let ag = || json!({ "type": "string", "description": "ton nom d'agent, toujours le même pendant ta part" });
    let compte = |d: &str| json!({ "type": "array", "description": d, "items": { "type": "object", "properties": { "cle": { "type": "string" }, "q": { "type": "integer" } }, "required": ["cle", "q"] } });
    vec![
        ("lire_projet", "État du projet. Par défaut : le plan, chaque scène et les étapes qui restent, avec leurs notes.", o(json!({ "partie": { "type": "string", "enum": ["resume", "pieces", "etapes", "reste", "tout"] } }), json!([]))),
        ("voir_pages", "Planche de 12 petites pages, pour comprendre la notice d'un coup d'œil.", o(json!({ "de": { "type": "integer" }, "a": { "type": "integer" } }), json!(["de", "a"]))),
        ("voir_page", "Une page en grand, avec une règle graduée de 0 à 1000. « zone » agrandit un détail.", o(json!({ "page": { "type": "integer" }, "zone": z() }), json!(["page"]))),
        ("chercher_piece", "Cherche une forme de pièce dans la bibliothèque LDraw, par numéro ou par mots anglais (« plate 2 x 4 », « slope 45 2 x 1 »). Rend les numéros et une image de chaque pièce.", o(json!({ "texte": { "type": "string" } }), json!(["texte"]))),
        ("lister_couleurs", "Numéros de toutes les couleurs LDraw.", o(json!({}), json!([]))),
        ("noter_plan", "Note le plan : à quoi sert chaque groupe de pages, et les sous-ensembles.", o(json!({
            "pages": { "type": "array", "items": { "type": "object", "properties": { "de": { "type": "integer" }, "a": { "type": "integer" }, "genre": { "type": "string", "enum": ["montage", "liste", "autre"] }, "scene": { "type": "string" } }, "required": ["de", "a", "genre"] } },
            "scenes": { "type": "array", "description": "« principal » et un nom court par sous-ensemble", "items": { "type": "object", "properties": { "id": { "type": "string" }, "nom": { "type": "string" } }, "required": ["id", "nom"] } },
            "auteur": { "type": "string", "description": "auteur du modèle, s'il est écrit" } }), json!(["pages", "scenes"]))),
        ("noter_pieces", "Note des pièces d'après la référence imprimée sur la notice (numéro LEGO, BrickLink ou LDraw). La forme officielle est trouvée toute seule ; une forme différente de la référence est refusée.", o(json!({ "pieces": { "type": "array", "items": { "type": "object", "properties": { "cle": { "type": "string", "description": "référence-couleur, ex. 3023-70" }, "reference": { "type": "string", "description": "numéro imprimé, tel quel" }, "dessin": { "type": "string", "description": "seulement si la référence est absente ou inconnue : numéro trouvé avec chercher_piece" }, "approche": { "type": "boolean", "description": "vrai si la vraie forme n'existe pas dans la bibliothèque et que la plus proche est utilisée" }, "couleur": { "type": "string" }, "nom": { "type": "string", "description": "nom court en français" }, "total": { "type": "integer", "description": "quantité dans la liste de la notice" } }, "required": ["cle", "couleur"] } } }), json!(["pieces"]))),
        ("noter_etapes", "Note ou corrige des étapes lues sur les pages.", o(json!({ "etapes": { "type": "array", "items": { "type": "object", "properties": {
            "n": { "type": "integer", "description": "page × 100 + rang de l'étape sur la page. Première étape de la page 12 : 1201, deuxième : 1202" }, "page": { "type": "integer" }, "imprime": { "type": "integer", "description": "numéro imprimé à côté de l'étape sur la page" }, "zone": z(),
            "cacher": { "type": "array", "description": "zones à ignorer dans la zone : encadrés, numéros, flèches", "items": z() },
            "scene": { "type": "string", "description": "« principal » ou l'id du sous-ensemble" }, "pieces": compte("pièces ajoutées à cette étape"), "sous": compte("sous-ensembles déjà montés posés à cette étape (cle = id de la scène)"),
            "fleches": { "type": "boolean", "description": "vrai si des pièces sont dessinées loin de leur place, au bout d'une flèche" }, "note": { "type": "string", "description": "où vont les pièces, si l'image est difficile" } }, "required": ["n", "page", "imprime", "zone", "scene", "pieces"] } }, "agent": ag() }), json!(["etapes"]))),
        ("prochaine_part", "Donne la prochaine part de travail libre, avec toutes ses consignes, et la réserve pour cet agent. À appeler pour commencer et après chaque part.", o(json!({ "agent": ag() }), json!(["agent"]))),
        ("part_finie", "Rend une part terminée. Refuse s'il reste un oubli, et dit lequel.", o(json!({ "part": { "type": "string", "description": "nom exact de la part, donné par prochaine_part" }, "agent": ag() }), json!(["part", "agent"]))),
        ("confirmer_page", "Seconde lecture d'une page par un agent DIFFÉRENT du lecteur : donne tes propres comptes, l'application les compare aux notes.", o(json!({ "page": { "type": "integer" }, "etapes": { "type": "integer", "description": "nombre d'étapes que tu comptes sur la page, sous-étapes comprises" }, "pieces": { "type": "integer", "description": "nombre total de pièces ajoutées sur la page, sans les sous-ensembles" }, "agent": ag() }), json!(["page", "etapes", "pieces", "agent"]))),
        ("page_sans_etape", "Cette page de montage ne contient aucune étape à construire.", o(json!({ "page": { "type": "integer" } }), json!(["page"]))),
        ("supprimer_etape", "Retire une étape notée par erreur.", o(json!({ "n": e() }), json!(["n"]))),
        ("proposer", "Calcule l'angle de la page et la place des pièces nouvelles. Montre la page et jusqu'à 4 propositions.", o(json!({ "etape": e() }), json!(["etape"]))),
        ("choisir", "Retient une des propositions.", o(json!({ "etape": e(), "numero": { "type": "integer" } }), json!(["etape", "numero"]))),
        ("placer", "Place les pièces à la main et montre le résultat. Unités : x et z en tenons (centre de la pièce), y en plaques (dessous de la pièce ; une brique = 3 plaques).", o(json!({ "etape": e(),
            "garder": { "type": "array", "items": { "type": "integer" }, "description": "numéros des pièces déjà bien placées à garder" },
            "poses": { "type": "array", "items": { "type": "object", "properties": { "cle": { "type": "string" }, "x": { "type": "number" }, "z": { "type": "number" }, "y": { "type": "number" }, "tour": { "type": "number", "description": "rotation en degrés : 0, 90, 180, 270" }, "sens": { "type": "string", "enum": ["haut", "bas", "+x", "-x", "+z", "-z"], "description": "vers où regardent les tenons de la pièce" }, "bascule": { "type": "number", "description": "angle en plus pour une pièce penchée" },
                "rotation": { "type": "array", "items": { "type": "number" }, "description": "rotation libre [x, y, z] en degrés autour des axes du modèle, après sens et tour ; marche aussi pour un sous-ensemble" }, "pivot": { "type": "array", "items": { "type": "number" }, "description": "point [x, y en plaques, z] autour duquel tourner : axe d'une charnière, bout d'une barre ; sinon le centre" },
                "pli": { "type": "number", "description": "angle de pliage d'une charnière complète (2429c01)" }, "courbe": { "type": "object", "description": "câble ou tuyau souple, tendu entre deux attaches : points [x, y en plaques, z] et directions de la pièce au départ et à l'arrivée", "properties": { "de": { "type": "array", "items": { "type": "number" } }, "a": { "type": "array", "items": { "type": "number" } }, "dir_de": { "type": "array", "items": { "type": "number" } }, "dir_a": { "type": "array", "items": { "type": "number" } } }, "required": ["de", "a"] } }, "required": ["cle"] } },
            "angle": { "type": "array", "items": { "type": "number" }, "description": "impose l'angle de la page [tour, hauteur] si le calcul se trompe" } }), json!(["etape", "poses"]))),
        ("voir_etape", "Montre l'étape : à côté de la page, ou sous un autre angle avec « tour » et « haut » (haut négatif = par dessous).", o(json!({ "etape": e(), "tour": { "type": "number" }, "haut": { "type": "number" } }), json!(["etape"]))),
        ("valider", "L'étape est bonne et vérifiée. Un doute n'est accepté qu'après trois essais.", o(json!({ "etape": e(), "normal": { "type": "string", "description": "pourquoi une pièce entre dans une autre, si c'est voulu : axe dans un trou, pince sur une barre" }, "doute": { "type": "string", "description": "en dernier recours : ce qui reste faux et ce que tu as essayé" }, "agent": ag() }), json!(["etape"]))),
        ("juger", "Relecture par un agent DIFFÉRENT du monteur : l'étape est-elle fidèle à la page ? Une étape refusée repart au monteur.", o(json!({ "etape": e(), "bon": { "type": "boolean" }, "compte": { "type": "integer", "description": "nombre de pièces ajoutées que tu comptes toi-même sur la page, sous-ensembles compris" }, "probleme": { "type": "string", "description": "ce qui est faux, précisément" }, "agent": ag() }), json!(["etape", "bon", "compte", "agent"]))),
        ("verifier", "Contrôle toute la notice et montre le modèle fini. Les points sont triés par genre, 50 à la fois.", o(json!({ "genre": { "type": "string", "enum": ["montage", "chocs", "quantites", "relecture", "notes"] }, "suite": { "type": "integer", "description": "numéro de la liste, si elle est longue" } }), json!([]))),
        ("terminer", "Fabrique la notice 3D et l'installe dans l'application. Refuse s'il reste quelque chose à vérifier.", o(json!({ "ecarts": { "type": "string", "description": "seulement si la notice papier elle-même a un écart : explique-le" } }), json!([]))),
    ]
}

#[cfg(test)]
mod essais {
    use super::*;
    /// Fabrique une page de notice, puis refait tout le chemin : pièces, étapes, placement, notice installée.
    #[test] fn page_vers_notice() {
        let r = std::env::temp_dir().join(format!("atelier-essai-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        Donnees::ouvrir(r.clone()).unwrap();
        let a = Atelier::new(r.clone(), biblio(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/donnees/pieces.bin"))).unwrap());
        let id = a.creer("Essai de page").unwrap();
        let p = |n: &str, t: F3, c: F3| Posee { f: a.forme(n).unwrap(), m: I3, t, c: faces(c) };
        let tout = [p("3001", [0.; 3], [180., 0., 0.]), p("3003", [1., 1.2, 0.], [30., 90., 168.]), p("3005", [-1.5, 1.2, 0.5], [244., 244., 244.])];
        let v = Vue { tour: 40., haut: 32., pose: 0, ech: 70., x: 420., y: 330., noir: false };
        for n in 1..=2 {
            let im = dessiner(&tout[..n * 2 - 1], &v, [205., 225., 240.], 900, 640);
            let mut t = Toile::new(900, 640);
            t.coller(&im.c, 900, 640, 0, 0);
            a.ajouter_page(&id, n as u32, &t.jpeg(900)).unwrap();
        }
        assert!(a.ajouter_page(&id, 3, b"pas une image").is_err());
        assert!(a.ajouter_page("../x", 1, &[0xff, 0xd8]).is_err());
        let o = |n: &str, v: Value| a.outil(&id, n, &v);
        assert!(o("noter_pieces", json!({ "pieces": [{ "cle": "x", "dessin": "3001", "couleur": "chaussette" }] })).is_err());
        o("noter_pieces", json!({ "pieces": [{ "cle": "a", "dessin": "3001", "couleur": "4" }, { "cle": "b", "dessin": "3003.dat", "couleur": "Bleu" }, { "cle": "c", "dessin": "3005", "couleur": "15" }] })).unwrap();
        o("noter_etapes", json!({ "etapes": [{ "n": 101, "page": 1, "zone": [0, 0, 1000, 1000], "scene": "principal", "pieces": [{ "cle": "a", "q": 1 }] }, { "n": 201, "page": 2, "zone": [0, 0, 1000, 1000], "pieces": [{ "cle": "b", "q": 1 }, { "cle": "c", "q": 1 }] }] })).unwrap();
        // rien ne se monte sans une seconde lecture, avec les bons comptes
        assert!(o("proposer", json!({ "etape": 101 })).err().unwrap().contains("confirmer_page"));
        for n in 1..=2 { o("voir_page", json!({ "page": n })).unwrap(); }
        assert!(o("confirmer_page", json!({ "page": 2, "etapes": 1, "pieces": 3, "agent": "b" })).err().unwrap().contains("Différence"));
        for n in 1..=2 { o("confirmer_page", json!({ "page": n, "etapes": 1, "pieces": n, "agent": "b" })).unwrap(); }
        assert!(o("proposer", json!({ "etape": 201 })).err().unwrap().contains("101"));
        o("proposer", json!({ "etape": 101 })).unwrap();
        o("valider", json!({ "etape": 101 })).unwrap();
        o("proposer", json!({ "etape": 201 })).unwrap();
        let q = a.lire(&id).unwrap();
        let e = q.etape(201).unwrap();
        assert!(e.ecart < 12., "écart {}", e.ecart);
        // la brique 2×4 est symétrique : l'ensemble peut être tourné d'un demi-tour
        let t = |c: &str| e.poses.iter().find(|x| x.cle == c).unwrap().t;
        let s = t("b")[0].signum();
        assert!((t("b")[0] * s - 1.).abs() < 0.05 && (t("c")[0] * s + 1.5).abs() < 0.05 && (t("c")[2] * s - 0.5).abs() < 0.05, "{:?} {:?}", t("b"), t("c"));
        o("valider", json!({ "etape": 201 })).unwrap();
        // placement à la main : même résultat, puis une erreur volontaire vue par le contrôle
        assert!(o("placer", json!({ "etape": 201, "garder": [1], "poses": [{ "cle": "c", "x": 40, "z": 0, "y": 3 }] })).unwrap().texte.contains("ne touche rien"));
        o("placer", json!({ "etape": 201, "poses": [{ "cle": "b", "x": s, "z": 0, "y": 3 }, { "cle": "c", "x": -1.5 * s, "z": 0.5 * s, "y": 3, "tour": 90 }] })).unwrap();
        o("valider", json!({ "etape": 201 })).unwrap();
        assert!(a.problemes(&a.lire(&id).unwrap()).is_empty());
        // rien ne sort sans la relecture d'un autre agent, et une étape refusée repart au montage
        assert!(o("terminer", json!({})).err().unwrap().contains("relues"));
        o("juger", json!({ "etape": 201, "bon": false, "probleme": "essai" })).unwrap();
        assert!(!a.lire(&id).unwrap().etape(201).unwrap().valide);
        assert!(o("valider", json!({ "etape": 201, "doute": "à vérifier" })).err().unwrap().contains("essai"));
        o("valider", json!({ "etape": 201, "agent": "m" })).unwrap();
        // le contrôleur doit être un autre, avoir compté et avoir regardé ; une étape refusée une fois demande deux avis
        let j = |n: u32, k: u32, g: &str| o("juger", json!({ "etape": n, "bon": true, "compte": k, "agent": g }));
        assert!(j(201, 2, "m").is_err() && j(201, 3, "c1").err().unwrap().contains("comptes") && j(201, 2, "c1").err().unwrap().contains("Regarde"));
        let voir = |n: u32| { o("voir_etape", json!({ "etape": n })).unwrap(); o("voir_etape", json!({ "etape": n, "tour": 120 })).unwrap(); };
        voir(201);
        assert!(j(201, 2, "c1").unwrap().texte.contains("second"));
        voir(201);
        assert!(j(201, 2, "c1").is_err());
        j(201, 2, "c2").unwrap(); voir(101); j(101, 1, "c1").unwrap();
        assert!(o("terminer", json!({})).err().unwrap().contains("finals"));
        for r in consignes::REGARDS { o("part_finie", json!({ "part": format!("final:{}", r.0), "agent": "f" })).unwrap(); }
        o("terminer", json!({})).unwrap();
        // la référence imprimée décide de la forme
        assert_eq!(a.reference("x223").as_deref(), Some("33320"));
        assert_eq!(a.reference("4073").as_deref(), Some("6141"));
        assert!(o("noter_pieces", json!({ "pieces": [{ "cle": "3023-70", "dessin": "3020", "couleur": "70" }] })).is_err());
        o("noter_pieces", json!({ "pieces": [{ "cle": "3023-70", "couleur": "70" }] })).unwrap();
        let n: Value = serde_json::from_slice(&fs::read(r.join("notices").join(a.lire(&id).unwrap().notice).join("notice.json")).unwrap()).unwrap();
        assert_eq!(n["D"]["etapes"].as_array().unwrap().len(), 2);
        assert!(n["G3"]["et"][1]["p"].as_array().unwrap().iter().all(|p| p[6] == 1.0));
        let _ = fs::remove_dir_all(&r);
    }
    /// La file de travail : chaque part une fois, deux agents pour chaque lecture, étapes sautées et couleurs confondues repérées.
    #[test] fn repartition() {
        let r = std::env::temp_dir().join(format!("atelier-parts-{}", std::process::id()));
        let _ = fs::remove_dir_all(&r);
        let a = Atelier::new(r.clone(), biblio(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/donnees/pieces.bin"))).unwrap());
        let id = a.creer("Parts").unwrap();
        let im = Toile::new(300, 300).jpeg(300);
        for n in 1..=5 { a.ajouter_page(&id, n, &im).unwrap() }
        let o = |n: &str, v: Value| a.outil(&id, n, &v);
        let part = |g: &str| o("prochaine_part", json!({ "agent": g })).unwrap().texte;
        let rendre = |x: &str, g: &str| o("part_finie", json!({ "part": x, "agent": g }));
        assert!(part("a").contains("PART « plan »") && part("b").contains("Rien de libre"));
        let plan = |fin: u32| o("noter_plan", json!({ "pages": [{ "de": 1, "a": 3, "genre": "montage", "scene": "principal" }, { "de": 4, "a": fin, "genre": "liste" }], "scenes": [{ "id": "principal", "nom": "Tout" }] }));
        assert!(plan(4).err().unwrap().contains("[5]"));
        plan(5).unwrap(); rendre("plan", "a").unwrap();
        assert!(part("a").contains("liste:4-5"));
        assert!(rendre("liste:4-5", "a").is_err());
        let pieces = |x: u32, y: u32| o("noter_pieces", json!({ "pieces": [{ "cle": "3023-70", "couleur": "70", "total": x }, { "cle": "3023-308", "couleur": "308", "total": y }] })).unwrap();
        pieces(9, 1); rendre("liste:4-5", "a").unwrap();
        assert!(part("a").contains("AUTRE agent"));
        assert!(part("b").contains("liste2:4-5"));
        pieces(2, 1); // une quantité trop grande peut être corrigée
        assert_eq!(a.lire(&id).unwrap().pieces[0].total, 2);
        rendre("liste2:4-5", "b").unwrap();
        assert!(part("a").contains("lire:1-3"));
        let e = |n: u32, i: u32, c: &str| json!({ "n": n * 100 + 1, "page": n, "imprime": i, "zone": [0, 0, 1000, 1000], "scene": "principal", "pieces": [{ "cle": c, "q": 1 }] });
        o("noter_etapes", json!({ "etapes": [e(1, 1, "3023-70"), e(2, 2, "3023-308")], "agent": "a" })).unwrap();
        assert!(rendre("lire:1-3", "a").err().unwrap().contains('3'));
        o("noter_etapes", json!({ "etapes": [e(3, 4, "3023-308")], "agent": "a" })).unwrap();
        rendre("lire:1-3", "a").unwrap();
        assert!(part("c").contains("relire:1-3"));
        for n in 1..=3 { let _ = o("voir_page", json!({ "page": n })); }
        assert!(o("confirmer_page", json!({ "page": 1, "etapes": 1, "pieces": 1, "agent": "a" })).is_err());
        for n in 1..=3 { o("confirmer_page", json!({ "page": n, "etapes": 1, "pieces": 1, "agent": "c" })).unwrap(); }
        rendre("relire:1-3", "c").unwrap();
        let t = part("d");
        assert!(t.contains("bilan:1") && t.contains("numéro d'étape 3 introuvable") && t.contains("confondue avec 3023-308"), "{t}");
        o("noter_etapes", json!({ "etapes": [e(3, 3, "3023-70")], "agent": "d" })).unwrap();
        rendre("bilan:1", "d").unwrap();
        assert!(part("d").contains("monter:principal") && part("e").contains("Rien de libre"));
        let _ = fs::remove_dir_all(&r);
    }
    #[test] fn sens() {
        for (s, u) in SENS { for t in [0., 90., 180., 270.] { let m = orienter(s, t, 0.).unwrap(); assert!(pt(mv(&m, [0., 1., 0.]), u) > 0.99); assert!((pt(m[0], cx(m[1], m[2])) - 1.).abs() < 1e-3) } }
        assert!(orienter("dehors", 0., 0.).is_err());
    }
}

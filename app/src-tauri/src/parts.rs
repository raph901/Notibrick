//! La répartition du travail : l'application donne les parts, dans l'ordre, et refuse ce qui n'est pas vérifié par un second agent.
use crate::{atelier::*, consignes as c, donnees::Res, moteur::R3};
use serde_json::Value;
use std::collections::BTreeSet;

/// Un agent arrêté en route : sa part est redonnée après ce temps.
const OUBLI: u64 = 25 * 60_000;
pub struct Part { pub id: String, pub role: &'static str, pub consigne: String, pub tache: String }
pub fn nom_agent(a: &Value) -> String { a["agent"].as_str().unwrap_or("").trim().chars().take(40).collect() }

impl Projet {
    /// Projets créés avec les vérifications doubles ; les anciens gardent leurs règles.
    pub fn strict(&self) -> bool { self.regles >= 2 }
    pub fn est_fait(&self, f: &str) -> bool { self.fait.iter().any(|x| x == f) }
    pub fn page_vue(&self, n: u32) -> bool { self.etapes.iter().any(|e| e.page == n) || self.est_fait(&format!("vide:{n}")) }
    pub fn page_confirmee(&self, n: u32) -> bool { self.est_fait(&format!("lu2:{n}")) }
    pub fn tranches(&self, genre: &str, k: u32) -> Vec<(u32, u32, String)> { self.plan.iter().filter(|x| x.genre == genre).flat_map(|x| (x.de..=x.a).step_by(k as usize).map(move |d| (d, (d + k - 1).min(x.a), x.scene.clone()))).collect() }
    /// Pages oubliées par le plan.
    pub fn pages_hors_plan(l: &[Plage], pages: u32) -> Vec<u32> { (1..=pages).filter(|n| !l.iter().any(|x| x.de <= *n && *n <= x.a)).collect() }
    /// Numéros imprimés qui sautent : une étape a sans doute été oubliée.
    pub fn numeros_perdus(&self) -> Vec<String> {
        let mut o = BTreeSet::new();
        let mut scenes: Vec<&str> = self.etapes.iter().map(|e| e.scene.as_str()).collect();
        scenes.sort_unstable(); scenes.dedup();
        for s in scenes {
            let l: Vec<&EtapeP> = self.etapes.iter().filter(|e| e.scene == s && e.imprime > 0).collect();
            for w in l.windows(2) {
                let (a, b) = (w[0], w[1]);
                if b.imprime <= a.imprime + 1 || b.imprime - a.imprime > 200 { continue }
                for m in a.imprime + 1..b.imprime { if !self.etapes.iter().any(|e| e.imprime == m && e.page >= a.page && e.page <= b.page) { o.insert((a.page, b.page, m)); } }
            }
        }
        o.into_iter().map(|(a, b, m)| format!("numéro d'étape {m} introuvable entre les pages {a} et {b} : étape oubliée ou numéro mal lu")).collect()
    }
}
impl Atelier {
    /// Étape difficile : deux contrôleurs doivent la trouver bonne.
    pub fn difficile(&self, p: &Projet, e: &EtapeP) -> bool {
        let droit = |m: &R3| m.iter().flatten().all(|x| x.abs() < 0.02 || x.abs() > 0.98);
        !e.doute.is_empty() || !e.normal.is_empty() || e.refus > 0 || e.ecart > 30. || !e.sous.is_empty() || e.pieces.iter().map(|c| c.q).sum::<u32>() >= 8 || e.poses.iter().any(|q| q.pli.is_some() || q.courbe.is_some() || !droit(&q.m)) || !self.controle(p, e).is_empty()
    }
    /// La prochaine part libre pour cet agent. `Err` : ce qu'il faut faire à la place.
    fn libre(&self, p: &Projet, moi: &str) -> Result<Part, String> {
        let t = maintenant();
        let pris: Vec<&str> = p.reserve.iter().filter(|r| r.1 != moi && t.saturating_sub(r.2) < OUBLI).map(|r| r.0.as_str()).collect();
        let part = |id: String, role: &'static str, consigne: &str, tache: String| Ok(Part { id, role, consigne: consigne.into(), tache });
        let mut autre = false;
        // une part et sa seconde lecture, par deux agents différents
        let doubles = |genre: &str, k: u32, un: &str, deux: &str, autre: &mut bool| -> Option<(bool, u32, u32, String, String)> {
            for (d, a, s) in p.tranches(genre, k) {
                let (x, y) = (format!("{un}:{d}-{a}"), format!("{deux}:{d}-{a}"));
                if !p.est_fait(&x) { if !pris.contains(&x.as_str()) { return Some((false, d, a, s, x)) } }
                else if !p.est_fait(&y) && !pris.contains(&y.as_str()) { if p.auteurs.get(&x).is_some_and(|q| q == moi) { *autre = true } else { return Some((true, d, a, s, y)) } }
            }
            None
        };
        let occupe = |debut: &[&str]| pris.iter().any(|x| debut.iter().any(|d| x.starts_with(d)));
        let attends = |autre: bool| Err::<Part, String>(if autre { "Rien pour toi : ce qui reste doit être relu par un AUTRE agent. Appelle prochaine_part avec un nouveau nom d'agent et un regard neuf (nouveau sous-agent si possible).".into() } else { "Rien de libre pour l'instant : d'autres agents finissent leur part et la suite en dépend. Arrête-toi ; le chef relance un agent dès que l'un d'eux a fini.".into() });
        if p.plan.is_empty() { return if occupe(&["plan"]) { attends(false) } else { part("plan".into(), "Chef", c::CHEF, format!("La notice « {} » a {} pages. Fais le plan.", p.nom, p.pages)) } }
        // projets commencés avec une ancienne version : ce qui est fait reste fait
        let ancien = !p.strict() && !p.etapes.is_empty() && p.plan.iter().filter(|x| x.genre == "montage").all(|x| (x.de..=x.a).all(|n| p.page_vue(n)));
        if ancien && !p.notice.is_empty() && p.etapes.iter().all(|e| e.valide) { return Err("Tout est fini : cette notice est déjà installée.".into()) }
        if !ancien { if let Some((second, d, a, _, id)) = doubles("liste", c::PAR_LISTE, "liste", "liste2", &mut autre) {
            return if second { part(id, "Vérificateur", c::INVENTAIRE, format!("Ta part : l'inventaire des pages {d} à {a}, déjà noté une fois.")) } else { part(id, "Chercheur", c::CHERCHEUR, format!("Ta part : l'inventaire des pages {d} à {a}.")) }
        }
        } if autre || occupe(&["liste"]) { return attends(autre) }
        if !ancien { if let Some((second, d, a, s, id)) = doubles("montage", c::PAR_LECTURE, "lire", "relire", &mut autre) {
            let s = if s.is_empty() { "principal".to_string() } else { s };
            return if second { part(id, "Second lecteur", c::CONTRE_LECTEUR, format!("Ta part : les pages {d} à {a}, déjà notées une fois.")) }
            else { part(id, "Lecteur", c::LECTEUR, format!("Ta part : les étapes des pages {d} à {a}, scène prévue : {s}. Scènes : {}. Les pièces connues sont dans lire_projet, partie « pieces ».", p.scenes.iter().map(|s| format!("{} ({})", s.id, s.nom)).collect::<Vec<_>>().join(", "))) }
        }
        } if autre || occupe(&["lire", "relire"]) { return attends(autre) }
        // les pertes : avant de monter, deux enquêtes au plus
        for id in ["bilan:1", "bilan:2"] {
            if ancien || p.est_fait(id) { continue }
            let l = self.pertes(p);
            if l.is_empty() { break }
            if occupe(&["bilan"]) { return attends(false) }
            return part(id.into(), "Enquêteur", c::RELECTEUR, format!("Points à éclaircir :\n- {}", l.iter().take(60).cloned().collect::<Vec<_>>().join("\n- ")));
        }
        // montage et contrôle avancent ensemble : une faute vue tôt n'est pas recopiée plus loin
        let en_main: BTreeSet<u32> = pris.iter().filter_map(|x| x.strip_prefix("juger:")).flat_map(|x| x.split(',').filter_map(|n| n.parse().ok()).collect::<Vec<u32>>()).collect();
        let ordre = p.scenes_en_ordre();
        let controle = |plein: bool, autre: &mut bool| -> Option<Part> {
            for s in &ordre {
                let tous: Vec<&EtapeP> = p.etapes.iter().filter(|e| e.scene == *s && e.valide && !e.relue && !en_main.contains(&e.n)).collect();
                let l: Vec<&EtapeP> = tous.iter().copied().filter(|e| moi.is_empty() || (e.monteur != moi && !e.juges.iter().any(|j| j == moi))).take(c::PAR_CONTROLE).collect();
                if l.len() < tous.len().min(c::PAR_CONTROLE) { *autre = true }
                let fini = !p.etapes.iter().any(|e| e.scene == *s && !e.valide);
                // pendant qu'on monte la scène, on attend un groupe complet
                if !plein && pris.contains(&format!("monter:{s}").as_str()) { continue }
                if l.is_empty() || (plein && l.len() < c::PAR_CONTROLE && !fini) { continue }
                let n = l.iter().map(|e| e.n.to_string()).collect::<Vec<_>>();
                let notes = l.iter().filter(|e| !e.doute.is_empty() || !e.normal.is_empty()).map(|e| format!("\n- {} : {}{}", e.n, e.doute, if e.normal.is_empty() { String::new() } else { format!(" (dit normal : {})", e.normal) })).collect::<String>();
                return Some(Part { id: format!("juger:{}", n.join(",")), role: "Contrôleur", consigne: c::CONTROLEUR.into(), tache: format!("Scène {s}. Étapes à juger : {}.{}", n.join(", "), if notes.is_empty() { String::new() } else { format!("\nNotes du monteur, à vérifier :{notes}") }) })
            }
            None
        };
        if let Some(x) = controle(true, &mut autre) { return Ok(x) }
        for s in &ordre {
            let id = format!("monter:{s}");
            if pris.contains(&id.as_str()) || p.depend(s).iter().any(|d| p.etapes.iter().any(|e| e.scene == *d && !e.valide)) { continue }
            let l: Vec<&EtapeP> = p.etapes.iter().filter(|e| e.scene == *s && !e.valide).take(c::PAR_MONTAGE).collect();
            let Some(e) = l.first() else { continue };
            if e.refus >= 2 { return part(id, "Expert", c::EXPERT, format!("Scène {s}, étape {} (page {}), refusée {} fois. Problème : « {} ».", e.n, e.page, e.refus, e.doute)) }
            let l: Vec<String> = l.iter().take_while(|e| e.refus < 2).map(|e| format!("- {}{}{}", e.n, if e.note.is_empty() { String::new() } else { format!(" : {}", e.note) }, if e.doute.is_empty() { String::new() } else { format!(" ; À CORRIGER : {}", e.doute) })).collect();
            return part(id, "Monteur", c::MONTEUR, format!("Scène {s}. Étapes à monter, dans cet ordre (proposer, regarder, corriger, valider) :\n{}", l.join("\n")))
        }
        if let Some(x) = controle(false, &mut autre) { return Ok(x) }
        if p.etapes.iter().any(|e| !e.valide || !e.relue) { return attends(autre && !occupe(&["monter", "juger"])) }
        if p.etapes.is_empty() { return Err("Aucune étape n'est notée. Vérifie le plan avec lire_projet, puis noter_plan.".into()) }
        for (k, _, t) in &c::REGARDS {
            let id = format!("final:{k}");
            if p.est_fait(&id) || pris.contains(&id.as_str()) { continue }
            if *k == "dernier" && occupe(&["final"]) { return attends(false) }
            return part(id, "Contrôleur final", &format!("{}\n{t}", c::FINAL), "Regarde le modèle fini.".into())
        }
        if occupe(&["final"]) { return attends(false) }
        Err("Tout est fini et vérifié. Le chef appelle terminer.".into())
    }
    /// Ce qui manque ou est en trop après la lecture.
    pub fn pertes(&self, p: &Projet) -> Vec<String> { self.tries(p).into_iter().filter(|x| x.0 == "quantites" || (x.0 == "montage" && !x.1.contains("rien n'est placé") && !x.1.contains("pas validée"))).map(|x| x.1).collect() }
    pub fn o_part(&self, id: &str, a: &Value) -> Res<Reponse> {
        let moi = nom_agent(a);
        if moi.is_empty() { return Err("Donne ton nom d'agent dans « agent » (ex. agent-3).".into()) }
        // choisir et réserver d'un seul coup : jamais deux agents sur la même part
        let r = self.modifier(id, |p| {
            let t = maintenant();
            p.reserve.retain(|r| t.saturating_sub(r.2) < OUBLI);
            p.reserve.retain(|r| r.1 != moi);
            Ok(match self.libre(p, &moi) {
                Ok(x) => { let cle = format!("role:{moi}"); let connu = p.auteurs.get(&cle).is_some_and(|r| r == x.role); p.auteurs.insert(cle, x.role.into()); p.reserve.push((x.id.clone(), moi.clone(), t)); Ok((x, connu)) }
                Err(e) => Err(e),
            })
        })?;
        Ok(Reponse { images: vec![], texte: match r {
            Err(e) => e,
            Ok((x, connu)) => format!("{}PART « {} » pour {moi}.\n{}\n\nQuand tout est fait : part_finie avec part = « {} » et agent = « {moi} ».", if connu { format!("Même rôle que ta part d'avant ({}), mêmes consignes.\n\n", x.role) } else { format!("{}\n{}\n\n", c::COMMUN, x.consigne) }, x.id, x.tache, x.id),
        } })
    }
    pub fn o_part_finie(&self, id: &str, a: &Value) -> Res<Reponse> {
        let (moi, x) = (nom_agent(a), a["part"].as_str().unwrap_or("").trim().to_string());
        let (genre, reste) = x.split_once(':').unwrap_or((&x, ""));
        let t = self.modifier(id, |p| {
            let pages = || -> Vec<u32> { reste.split_once('-').and_then(|(d, a)| Some((d.parse().ok()?, a.parse().ok()?))).map_or(vec![], |(d, a): (u32, u32)| (d..=a.min(p.pages)).collect()) };
            let nums = |l: Vec<u32>| l.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
            let mut noter = true;
            match genre {
                "plan" => { if p.plan.is_empty() { return Err("Le plan n'est pas noté : appelle noter_plan.".into()) } noter = false }
                "liste" => if !p.pieces.iter().any(|k| k.total > 0) { return Err("Aucune quantité n'est notée. Donne « total » dans noter_pieces.".into()) },
                "liste2" | "relire" => {
                    let un = format!("{}:{reste}", if genre == "liste2" { "liste" } else { "lire" });
                    if !p.est_fait(&un) { return Err("La première lecture n'est pas finie.".into()) }
                    if !moi.is_empty() && p.auteurs.get(&un) == Some(&moi) { return Err("Tu as fait la première lecture : un autre agent doit faire la seconde.".into()) }
                    if genre == "relire" { let l: Vec<u32> = pages().into_iter().filter(|n| !p.page_confirmee(*n)).collect(); if !l.is_empty() { return Err(format!("Pages à confirmer avec confirmer_page : {}.", nums(l))) } }
                }
                "lire" => { let l: Vec<u32> = pages().into_iter().filter(|n| !p.page_vue(*n)).collect(); if !l.is_empty() { return Err(format!("Pages sans étape notée : {}. Utilise noter_etapes, ou page_sans_etape.", nums(l))) } }
                "bilan" | "final" => {}
                "monter" | "juger" => noter = false,
                _ => return Err(format!("La part « {x} » n'existe pas.")),
            }
            if noter && !p.est_fait(&x) { p.fait.push(x.clone()); if !moi.is_empty() { p.auteurs.insert(x.clone(), moi.clone()); } }
            p.reserve.retain(|r| r.0 != x);
            Ok("Part rendue. Appelle prochaine_part pour la suite, ou arrête-toi si tu en as déjà fait trois.".to_string())
        })?;
        Ok(Reponse { texte: t, images: vec![] })
    }
    /// La seconde lecture : l'agent donne ses propres comptes, l'application compare.
    pub fn o_confirmer(&self, id: &str, a: &Value) -> Res<Reponse> {
        let (moi, n) = (nom_agent(a), n32(a, "page")?);
        let (et, pi) = (n32(a, "etapes")?, n32(a, "pieces")?);
        let t = self.modifier(id, |p| {
            if n == 0 || n > p.pages { return Err(format!("Il y a {} pages.", p.pages)) }
            if !moi.is_empty() && p.auteurs.get(&format!("page:{n}")) == Some(&moi) { return Err("Tu as noté cette page : un autre agent doit la confirmer.".into()) }
            if !p.pages_lues.contains(&n) { return Err(format!("Regarde d'abord la page {n} avec voir_page.")) }
            let l: Vec<&EtapeP> = p.etapes.iter().filter(|e| e.page == n).collect();
            let (e2, p2) = (l.len() as u32, l.iter().flat_map(|e| &e.pieces).map(|c| c.q).sum::<u32>());
            if (e2, p2) != (et, pi) {
                let d = l.iter().map(|e| format!("\n- {} (imprimé {}, {}) : {}{}", e.n, e.imprime, e.scene, e.pieces.iter().map(|c| format!("{}× {}", c.q, c.cle)).collect::<Vec<_>>().join(", "), e.sous.iter().map(|c| format!(" + {}× sous-ensemble {}", c.q, c.cle)).collect::<String>())).collect::<String>();
                return Err(format!("Différence sur la page {n} : tu comptes {et} étape(s) et {pi} pièce(s), les notes disent {e2} et {p2}.{d}\nAgrandis la page, trouve l'erreur, corrige les notes ou ton compte, puis confirme de nouveau."))
            }
            for c in l.iter().flat_map(|e| &e.pieces) { if !p.pieces.iter().any(|k| k.cle == c.cle) { return Err(format!("La pièce {} n'est pas notée : noter_pieces.", c.cle)) } }
            if !p.page_confirmee(n) { p.fait.push(format!("lu2:{n}")) }
            if l.is_empty() && !p.est_fait(&format!("vide:{n}")) { p.fait.push(format!("vide:{n}")) }
            p.dire(format!("Page {n} : relue par un second agent, tout est là."));
            Ok(format!("Page {n} confirmée."))
        })?;
        Ok(Reponse { texte: t, images: vec![] })
    }
}

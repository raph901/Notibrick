//! Noms français des pièces et des couleurs, à partir des descriptions LDraw.
pub fn couleur(n: &str) -> String {
    let base = |n: &str| -> String {
        match n {
            "Black" => "Noir", "Blue" => "Bleu", "Green" => "Vert", "Dark_Turquoise" => "Turquoise foncé", "Red" => "Rouge", "Dark_Pink" => "Rose foncé", "Brown" => "Brun", "Light_Grey" => "Gris clair ancien", "Dark_Grey" => "Gris foncé ancien",
            "Light_Blue" => "Bleu clair", "Bright_Green" => "Vert vif", "Light_Turquoise" => "Turquoise clair", "Salmon" => "Saumon", "Pink" => "Rose", "Yellow" => "Jaune", "White" => "Blanc", "Light_Green" => "Vert clair", "Light_Yellow" => "Jaune clair",
            "Tan" => "Beige", "Dark_Tan" => "Beige foncé", "Purple" => "Violet", "Violet" => "Violet", "Orange" => "Orange", "Magenta" => "Magenta", "Lime" => "Vert citron", "Bright_Pink" => "Rose vif", "Light_Pink" => "Rose clair", "Medium_Lavender" => "Lavande moyen", "Lavender" => "Lavande",
            "Reddish_Brown" => "Brun-rouge", "Light_Bluish_Grey" => "Gris clair", "Dark_Bluish_Grey" => "Gris foncé", "Medium_Blue" => "Bleu moyen", "Medium_Green" => "Vert moyen", "Light_Nougat" => "Nougat clair", "Medium_Nougat" => "Nougat moyen", "Nougat" => "Nougat", "Dark_Nougat" => "Nougat foncé",
            "Medium_Brown" => "Brun moyen", "Aqua" => "Aqua", "Light_Aqua" => "Aqua clair", "Bright_Light_Orange" => "Orange clair vif", "Bright_Light_Blue" => "Bleu clair vif", "Bright_Light_Yellow" => "Jaune clair vif", "Sky_Blue" => "Bleu ciel", "Dark_Blue" => "Bleu foncé", "Dark_Green" => "Vert foncé",
            "Dark_Brown" => "Brun foncé", "Dark_Red" => "Rouge foncé", "Dark_Orange" => "Orange foncé", "Medium_Orange" => "Orange moyen", "Light_Orange" => "Orange clair", "Dark_Azure" => "Azur foncé", "Medium_Azure" => "Azur moyen", "Yellowish_Green" => "Vert jaunâtre", "Olive_Green" => "Vert olive",
            "Sand_Red" => "Rouge sable", "Sand_Green" => "Vert sable", "Sand_Blue" => "Bleu sable", "Sand_Purple" => "Violet sable", "Coral" => "Corail", "Vibrant_Yellow" => "Jaune fluo", "Rust" => "Rouille", "Copper" => "Cuivre", "Clear" => "clair", "Neon_Orange" => "Orange néon", "Neon_Green" => "Vert néon", "Neon_Yellow" => "Jaune néon",
            "Very_Light_Blue" => "Bleu très clair", "Bright_Light_Green" => "Vert clair vif", "Very_Light_Bluish_Grey" | "Very_Light_Grey" => "Gris très clair", "Gold" => "Or", "Silver" => "Argent", "Light_Gold" => "Or clair", "Dark_Gold" => "Or foncé", "Milky_White" => "Blanc laiteux", "Light_Lime" => "Citron clair", "Medium_Lime" => "Citron moyen",
            _ => return n.replace('_', " "),
        }.into()
    };
    if n == "Trans_Clear" { return "Transparent".into() }
    for (p, f) in [("Glitter_Trans_", "Transparent pailleté "), ("Opal_Trans_", "Transparent opale "), ("Rubber_Trans_", "Caoutchouc transparent "), ("Trans_", "Transparent "), ("Chrome_", "Chromé "), ("Pearl_", "Nacré "), ("Flat_", "Mat "), ("Metallic_", "Métallisé "), ("Rubber_", "Caoutchouc ")] {
        if let Some(r) = n.strip_prefix(p) { return format!("{f}{}", base(r).to_lowercase()) }
    }
    base(n)
}

const TETES: &[(&str, &str)] = &[
    ("Technic Brick", "Brique Technic"), ("Technic Beam", "Poutre Technic"), ("Technic Axle Joiner", "Raccord d'axe Technic"), ("Technic Axle Pin", "Pin avec axe Technic"), ("Technic Axle", "Axe Technic"), ("Technic Pin Joiner", "Raccord de pin Technic"), ("Technic Pin", "Pin Technic"), ("Technic Bush", "Bague Technic"), ("Technic Gear", "Engrenage Technic"), ("Technic Angle Connector", "Connecteur d'angle Technic"), ("Technic Connector", "Connecteur Technic"), ("Technic Plate", "Plaque Technic"), ("Technic Panel", "Panneau Technic"), ("Technic Turntable", "Plateau tournant Technic"), ("Technic", "Technic"),
    ("Slope Brick Curved", "Pente courbe"), ("Slope Brick", "Pente"), ("Slope Plate", "Pente"), ("Slope", "Pente"), ("Brick Round", "Brique ronde"), ("Brick", "Brique"), ("Plate Round", "Plaque ronde"), ("Plate", "Plaque"), ("Tile Round", "Tuile ronde"), ("Tile", "Tuile"),
    ("Wedge-Plate", "Plaque en aile"), ("Wedge", "Aile"), ("Wing", "Aile"), ("Baseplate", "Plaque de base"), ("Hinge Brick", "Brique charnière"), ("Hinge Plate", "Plaque charnière"), ("Hinge", "Charnière"), ("Arch", "Arche"), ("Cone", "Cône"), ("Cylinder", "Cylindre"), ("Dish", "Parabole"), ("Panel", "Panneau"), ("Bracket", "Équerre"), ("Bar", "Barre"), ("Turntable", "Plateau tournant"),
    ("Wheel Rim", "Jante"), ("Wheel", "Roue"), ("Tyre", "Pneu"), ("Windscreen", "Pare-brise"), ("Window", "Fenêtre"), ("Glass for Window", "Vitre de fenêtre"), ("Glass", "Vitre"), ("Door", "Porte"), ("Fence", "Barrière"), ("Ladder", "Échelle"), ("Container", "Conteneur"), ("Box", "Boîte"), ("Flag", "Drapeau"), ("Antenna", "Antenne"), ("Propeller", "Hélice"), ("Support", "Support"), ("Stairs", "Escalier"), ("Tail", "Empennage"), ("Roof", "Toit"), ("Boat", "Bateau"), ("Car", "Voiture"), ("Train", "Train"), ("Animal", "Animal"), ("Plant", "Plante"), ("Magnet", "Aimant"),
    ("Minifig Head", "Tête de figurine"), ("Minifig Torso", "Torse de figurine"), ("Minifig Hips and Legs", "Jambes de figurine"), ("Minifig Hips", "Hanches de figurine"), ("Minifig Leg", "Jambe de figurine"), ("Minifig Arm", "Bras de figurine"), ("Minifig Hand", "Main de figurine"), ("Minifig Helmet", "Casque de figurine"), ("Minifig Hair", "Cheveux de figurine"), ("Minifig Hat", "Chapeau de figurine"), ("Minifig", "Accessoire de figurine"), ("Friends", "Friends"), ("Duplo Brick", "Brique Duplo"), ("Duplo Plate", "Plaque Duplo"), ("Electric", "Élément électrique"),
];
const MOTS: &[(&str, &str)] = &[
    ("with", "avec"), ("without", "sans"), ("and", "et"), ("on", "sur"), ("for", "pour"), ("in", "dans"), ("at", "à"), ("Stud", "tenon"), ("Studs", "tenons"), ("Side", "côté"), ("Sides", "côtés"), ("Two", "2"), ("One", "1"), ("Three", "3"), ("Four", "4"), ("Hole", "trou"), ("Holes", "trous"), ("Pegholes", "trous de pin"), ("Peghole", "trou de pin"), ("Axlehole", "trou d'axe"), ("Axle", "axe"), ("Pin", "pin"), ("Pins", "pins"), ("Clip", "clip"), ("Clips", "clips"), ("Handle", "poignée"), ("Bar", "barre"), ("Bars", "barres"), ("Open", "ouvert"), ("Closed", "fermé"), ("Centre", "centre"), ("Ends", "bouts"), ("End", "bout"), ("Underside", "dessous"), ("Bottom", "dessous"), ("Vertical", "vertical"), ("Horizontal", "horizontal"), ("Small", "petit"), ("Large", "grand"), ("Short", "court"), ("Thin", "fin"), ("Thick", "épais"), ("Crate", "caisse"), ("Trapezoid", "trapèze"), ("Triangular", "triangulaire"), ("Square", "carré"), ("Reinforcement", "renfort"), ("Reinforced", "renforcé"), ("Ribs", "nervures"), ("between", "entre"), ("Angled", "incliné"), ("Flat", "plat"), ("Smooth", "lisse"), ("Offset", "décalé"), ("Up", "vers le haut"), ("Down", "vers le bas"), ("Front", "avant"), ("Back", "arrière"), ("Rounded", "arrondi"), ("Ball", "boule"), ("Socket", "rotule"), ("Spoke", "rayon"), ("Spokes", "rayons"), ("Lever", "levier"), ("Half", "moitié"), ("Extended", "prolongé"), ("-", ""),
];
const SUITES: &[(&str, &str)] = &[
    ("with Studs on Two Sides", "avec tenons sur 2 côtés"), ("with Studs on 1 Side", "avec tenons sur un côté"), ("with Studs on Side", "avec tenons sur le côté"), ("with Stud on 1 Side", "avec tenon sur un côté"), ("with Headlight", "phare"), ("with Groove", ""), ("without Groove", "sans rainure"), ("with Hollow Studs", "à tenons creux"), ("with Hollow Stud", "à tenon creux"), ("with Hole", "avec trou"), ("with Holes", "avec trous"), ("with Hole and Snapstud", "avec trou"), ("with Round Ends and 2 Open Studs", "à bouts arrondis"), ("with Hollow Stud Open", "à tenon creux"), ("without Centre Stud", "sans tenon central"), ("with Centre Stud", "avec tenon central"), ("without Centre Studs", "sans tenons centraux"),
    ("with Handle", "avec poignée"), ("with Clip", "avec clip"), ("with Clips", "avec clips"), ("with Towball", "avec rotule"), ("with Bar", "avec barre"), ("with Grille", "à grille"), ("with Stop", "avec butée"), ("with Friction", "à friction"), ("with Friction and Slots", "à friction"), ("with Axlehole", "avec trou d'axe"), ("with Axle Hole", "avec trou d'axe"), ("with Pin", "avec pin"), ("with Pins", "avec pins"), ("with Holder", "avec support"),
    ("Double", "double"), ("Triple", "triple"), ("Quadruple", "quadruple"), ("Inverted", "inversée"), ("Curved", "courbe"), ("Round", "ronde"), ("Rounded", "arrondie"), ("without Corner", "à coin coupé"), ("Corner", "d'angle"), ("Corner Round", "d'angle arrondie"), ("Left", "gauche"), ("Right", "droite"), ("Long", "longue"), ("Straight", "droite"), ("Grille", "grille"), ("Base", "socle"), ("Top", "dessus"), ("Hollow", "creuse"), ("Tooth", "dents"),
];
fn nombre(t: &str) -> bool { t.starts_with(|c: char| c.is_ascii_digit()) && t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '/')) }

/// « Slope Brick 45  2 x  1 Double » -> (« Pente 45° double », « 2×1 »)
pub fn nommer(desc: &str, reference: &str) -> (String, String) {
    let d = desc.trim_start_matches(['~', '=', '_']);
    let mots: Vec<&str> = d.split_whitespace().filter(|m| !m.starts_with('(')).collect();
    if mots.is_empty() { return ("Pièce".into(), reference.into()) }
    let (mut taille, mut reste) = (String::new(), vec![]);
    let mut i = 0;
    while i < mots.len() {
        if taille.is_empty() && nombre(mots[i]) && mots.get(i + 1) == Some(&"x") && mots.get(i + 2).is_some_and(|m| nombre(m)) {
            taille = mots[i].into();
            i += 1;
            while mots.get(i) == Some(&"x") && mots.get(i + 1).is_some_and(|m| nombre(m)) {
                taille += &format!("×{}", mots[i + 1]);
                i += 2;
                if mots.get(i).is_some_and(|m| m.contains('/') && nombre(m)) { taille += &format!(" {}", mots[i]); i += 1 }
            }
            continue
        }
        reste.push(mots[i]);
        i += 1;
    }
    for (a, f) in [("1.667", "1⅔"), ("1.333", "1⅓"), ("2.667", "2⅔"), ("0.667", "⅔"), ("0.333", "⅓"), ("2/3", "⅔"), ("1/3", "⅓"), ("0.5", "½")] { taille = taille.replace(a, f) }
    taille = taille.replace(" ⅔", "⅔").replace(" ⅓", "⅓");
    let r = reste.join(" ");
    let (mut nom, mut suite) = (String::new(), r.clone());
    for (a, f) in TETES { if r == *a || r.strip_prefix(a).is_some_and(|s| s.starts_with(' ')) { nom = f.to_string(); suite = r[a.len()..].trim().into(); break } }
    if nom.is_empty() { return (r, if taille.is_empty() { reference.into() } else { taille }) }
    // longueur seule (axe, poutre) ou angle (pente)
    let s: Vec<&str> = suite.split_whitespace().collect();
    if let Some(n) = s.first().filter(|m| nombre(m)) {
        if nom.starts_with("Pente") { nom += &format!(" {n}°") } else if taille.is_empty() { taille = format!("{n} L") } else { nom += &format!(" {n}") }
        suite = s[1..].join(" ");
    }
    if !suite.is_empty() {
        let mut o = vec![];
        let mut t = suite.as_str();
        while !t.is_empty() {
            let m = SUITES.iter().filter(|(a, _)| t == *a || t.strip_prefix(a).is_some_and(|x| x.starts_with(' '))).max_by_key(|x| x.0.len());
            match m { Some((a, f)) => { if !f.is_empty() { o.push(f.to_string()) } t = t[a.len()..].trim_start() } None => { let (a, b) = t.split_once(' ').unwrap_or((t, "")); let f = MOTS.iter().find(|m| m.0 == a).map_or(a, |m| m.1); if !f.is_empty() { o.push(f.into()) } t = b } }
        }
        if !o.is_empty() { nom += &format!(" {}", o.join(" ")) }
    }
    (nom.chars().take(80).collect(), if taille.is_empty() { reference.into() } else { taille })
}

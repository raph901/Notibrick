# Pour les développeurs (Tauri 2)
- `app/dist` : interface. `app/src-tauri` : partie Rust.
  - `ldraw.rs` lit LDraw (.ldr, .mpd) et Studio (.io) ; `pieces.rs` lit la bibliothèque de pièces ; `noms.rs` donne les noms français ; `donnees.rs` gère les notices et la progression.
- Construire sur Windows : installer Rust, puis `npm i -g @tauri-apps/cli@2`, puis dans `app/src-tauri` : `tauri build`.
- Tests : `cargo test --release --lib`.
- Un fichier `.notice` est un zip : `infos.json`, `notice.json`, images `.webp`.
- `donnees/pieces.bin` : LDraw Parts Library (LDraw.org, CC BY 2.0), allégée par `outils/biblio.py`. Auteurs : `donnees/auteurs.txt`.
- Moteur 3D : three.js (MIT). Polices Red Hat (SIL OFL).
- Aucune notice n'est incluse. N'ajoutez pas ici de notices dont vous n'avez pas les droits.
- `salle.rs` : salle locale pour construire à plusieurs (petit serveur sur le réseau de la maison, ports 47370 et 47375, code à 6 chiffres) ; `invite.js` : page des invités ; `app/dist/modules/salle.js` : partage du travail et écrans.

## Notices papier et IA de la personne
- `atelier.rs` : projet de conversion (`projets/<id>` : pages, étapes, pièces) et outils donnés à l'IA. `moteur.rs` trouve l'angle de la page et la place des pièces en comparant les images, sans IA. `vision.rs` dessine le modèle. `consignes.rs` contient les consignes prêtes, une par rôle.
- `ia.rs` : clé API (Claude, OpenAI, Gemini, local, compatible OpenAI) et agents en parallèle. La clé est chiffrée par Windows (DPAPI) ; ailleurs, `ia.json` n'est lisible que par la personne.
- `parts.rs` : répartit le travail entre les agents (`prochaine_part`, `part_finie`, `confirmer_page`), impose deux lecteurs par page et deux contrôleurs par étape difficile, repère les pièces et numéros d'étape perdus. `consignes.rs` : le texte de chaque rôle.
- `mcp.rs` : serveur MCP, lancé par `mes-notices-3d --mcp` (entrée et sortie standard). Outil à appeler en premier : `consigne`.
- `app/dist/modules/ia.js` : écrans. `app/dist/lib/pdf` : PDF.js (Apache 2.0), qui transforme le PDF en images sur l'appareil.
- `mcp.rs` fabrique aussi le paquet `.mcpb` (installation en un clic dans Claude). Sous Windows, les projets sont dans le dossier personnel « Mes notices 3D », car Claude ne partage pas AppData.
- `sens.rs` : ordre et direction de pose de chaque pièce (dessus, dessous, côté), calculés à la fabrication de la notice. `souple.rs` : câbles courbés et charnières pliées. Une étape doit être relue par un autre agent (`juger`) avant `terminer`.
- Augmenter `FABRICATION` dans `atelier.rs` fait refaire une fois les notices venant d'un projet papier.
- `app/dist/modules/tuto.js` : tutoriel du premier lancement. `tel.js` : écran des téléphones. `ia.js` : écrans pour brancher une IA.
- `outils/tout_en_un.py` : fabrique le ZIP à distribuer (installateur, extension Claude, guide).
- L'interface se modifie directement dans `app/dist`. Il n'y a pas d'étape de construction pour cette partie.

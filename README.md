# Notibrick

**Vos notices de briques, en 3D, étape par étape.** Tournez le modèle, touchez une pièce pour voir où elle se pose, et construisez à plusieurs avec vos téléphones.

Notibrick est le nom du projet. Une fois installée, l'application s'appelle **Mes notices 3D**.

![Une étape de construction en 3D sur ordinateur](docs/images/ordinateur.png)

## Télécharger

### [Aller à la page de téléchargement](../../releases/latest)

| Fichier | Pour qui |
|---|---|
| `Mes-notices-3D-Windows.exe` | **Windows 10 et 11** (64 bits) |
| `Mes-notices-3D-Linux.deb` | **Linux** : Debian, Ubuntu et dérivés (64 bits) |
| `Mes-notices-3D-Claude.mcpb` | Facultatif, sous Windows : relie l'application à Claude |

Ne prenez pas « Source code » : c'est pour les développeurs. Il n'y a pas encore de version Mac. Sur iPhone et Android, on rejoint une partie avec le navigateur, sans rien installer.

**Installer sous Windows**

1. Ouvrez `Mes-notices-3D-Windows.exe` et suivez l'installation.
2. Si Windows affiche « Windows a protégé votre ordinateur », cliquez sur **Informations complémentaires**, puis **Exécuter quand même**. Ce message apparaît parce que l'application n'a pas de signature payante. Ne le faites que si le fichier vient de cette page.
3. Ouvrez **Mes notices 3D**. Un tutoriel d'une minute vous montre les gestes.

**Installer sous Linux**

```sh
sudo apt install ./Mes-notices-3D-Linux.deb
```

![Le tutoriel du premier lancement](docs/images/tutoriel.png)

## Ce que vous pouvez faire

**Construire**

- Tourner et agrandir chaque étape en 3D.
- Toucher une pièce pour la lever et voir ce qu'il y a dessous.
- Avancer ou reculer l'animation de pose d'une pièce, ou de deux gros modules.
- Comparer votre avancement au modèle fini.
- Reprendre où vous en étiez : la progression est gardée toute seule.

**Gérer les pièces**

- Préparer et cocher les pièces avant de commencer.
- Noter les pièces manquantes et voir par quoi les remplacer.
- Distinguer les couleurs qui se ressemblent.
- Chercher une pièce avec une photo (encore à l'essai).
- Démonter le modèle dans le bon ordre.

**Pour le confort**

- Texte plus grand, animations plus lentes, écran qui reste allumé.
- Un petit dessin pour chaque couleur, utile aux personnes daltoniennes.

**Sur téléphone**

Le modèle prend tout l'écran. Les boutons sont en bas, sous les pouces.

<img src="docs/images/telephone.png" alt="Une étape sur un téléphone tenu droit" width="260">

## Ajouter une notice

Cliquez sur **Ajouter une notice**, puis choisissez votre fichier.

| Votre fichier | IA nécessaire ? | Internet nécessaire ? |
|---|---|---|
| `.notice` | Non | Non |
| Studio (`.io`) ou LDraw (`.ldr`, `.mpd`) | Non | Non |
| Notice papier en PDF | Oui | Oui, sauf avec une IA sur votre ordinateur |

## Brancher une IA pour les PDF

Dans l'application, cliquez sur **Mon IA** et choisissez ce que vous avez. Les écrans vous guident.

![L'écran Mon IA et ses quatre choix](docs/images/mon-ia.png)

### J'ai Claude (le plus simple)

Avec un abonnement Claude, sans clé à créer.

1. Installez [l'application Claude](https://claude.ai/download) et connectez-vous.
2. Ouvrez Mes notices 3D une première fois.
3. Cliquez sur **Mon IA**, **J'ai Claude**, puis **Installer dans Claude**. Claude s'ouvre : cliquez sur **Installer**.
4. Fermez Claude complètement, puis rouvrez-le.
5. Choisissez votre PDF dans Mes notices 3D, copiez la demande préparée, et collez-la dans Claude.

Claude ne s'ouvre pas ? Téléchargez `Mes-notices-3D-Claude.mcpb`. Dans Claude, ouvrez **Paramètres**, **Application de bureau**, **Extensions : Gérer**, **Paramètres avancés**, **Installer une extension**, et choisissez ce fichier.

### Je veux utiliser une clé

Une clé est un code secret qui relie l'application à votre compte. Vous payez à l'usage chez le fournisseur. Un abonnement Claude ou ChatGPT ne paie pas une clé.

1. Créez votre clé chez [Claude](https://platform.claude.com/settings/keys), [GPT](https://platform.openai.com/api-keys) ou [Gemini](https://aistudio.google.com/apikey).
2. Dans l'application : **Mon IA**, **Je veux utiliser une clé**, puis collez-la.
3. Cliquez sur **Vérifier ma clé**.

Ne montrez votre clé à personne et ne la mettez jamais sur GitHub.

### Une IA sur mon ordinateur

Gratuit, mais il faut une bonne carte graphique, et le résultat est souvent moins juste.

1. Installez [LM Studio](https://lmstudio.ai/) ou [Ollama](https://ollama.com/download), puis un modèle qui voit les images.
2. Dans LM Studio, ouvrez **Developer** et activez **Start server**.
3. Dans l'application : **Mon IA**, **Une IA sur mon ordinateur**, **Chercher mon IA**.

### Un autre logiciel (MCP)

Pour Claude Code, Codex ou un autre logiciel compatible MCP : **Mon IA**, puis **Un autre logiciel**. L'application affiche la commande exacte à copier.

## Comment un PDF devient une notice 3D

Plusieurs agents se partagent le travail, et l'application vérifie ce qu'ils font.

1. Un agent lit l'inventaire et les étapes. Un **autre agent** relit chaque page et recompte.
2. L'application cherche les étapes oubliées, les pièces en trop ou en moins et les couleurs confondues.
3. Les pièces sont placées avec leur vraie forme, d'après leur référence.
4. Un agent ne contrôle jamais son propre travail. Une étape difficile demande deux avis.
5. Le modèle fini passe quatre derniers contrôles.

**À savoir avant de commencer**

- Commencez par une petite notice. Une grande peut prendre des heures et coûter cher.
- Des erreurs peuvent rester. Vous pouvez demander une correction, étape par étape.
- Si le travail s'arrête, il reprend au même endroit.
- N'utilisez que des notices que vous avez le droit d'utiliser.

## Construire à plusieurs

De 2 à 4 personnes, chacune sur son écran.

1. Ouvrez une notice, puis **Outils**, **Construire à plusieurs**.
2. Vos amis scannent le QR code avec leur téléphone.
3. Chacun construit sa partie, puis vous assemblez.

Tous les appareils doivent être sur la même box ou le même Wi-Fi.

## Un problème ?

| Problème | Solution |
|---|---|
| Page blanche sur le téléphone | Acceptez la demande du pare-feu Windows. Évitez le Wi-Fi « invité ». |
| Claude ne trouve pas `mes-notices-3d` | Fermez Claude complètement et rouvrez-le. Sinon, réinstallez l'extension. |
| « Claude a une ancienne version » | **Mon IA**, puis **Mettre à jour dans Claude**. |
| « L'IA refuse votre clé » | Recopiez la clé en entier et vérifiez votre crédit. |
| L'IA s'est arrêtée | La limite est atteinte. Relancez plus tard : elle continue. |
| Une étape est fausse | Ouvrez le projet, puis **Changer quelque chose dans une étape**. |

Toujours bloqué ? Ouvrez une [issue](../../issues) avec une capture et le numéro de l'étape. Cachez votre clé et vos informations personnelles.

## Vie privée

- Vos notices et votre progression restent sur votre ordinateur.
- Avec une IA en ligne, les pages de la notice choisie et vos demandes de correction sont envoyées à cette IA. L'application n'envoie rien d'autre.
- Votre clé ne part que chez le fournisseur choisi. Windows la garde chiffrée.
- La construction à plusieurs passe par votre réseau, pas par Internet.

## Pour les développeurs

Rust et Tauri 2, affichage avec three.js. Il faut [Rust](https://rustup.rs) et les [outils demandés par Tauri](https://tauri.app/start/prerequisites/).

```sh
npm i -g @tauri-apps/cli@2
cd app/src-tauri
cargo test --release --lib
tauri build
```

Le rôle de chaque fichier est expliqué dans [docs/developper.md](docs/developper.md).

## Merci à

- [LDraw.org](https://www.ldraw.org) pour les formes des pièces : LDraw Parts Library, CC BY 2.0, fichiers allégés. Auteurs dans [`auteurs.txt`](app/src-tauri/donnees/auteurs.txt).
- [three.js](https://threejs.org) (MIT), [PDF.js](https://mozilla.github.io/pdf.js/) (Apache 2.0), [Tauri](https://tauri.app) (MIT ou Apache 2.0) et les polices Red Hat (SIL OFL).

LEGO® est une marque du groupe LEGO, qui n'approuve ni ne sponsorise ce projet. Studio est un logiciel de BrickLink. Aucune notice officielle n'est fournie ici.

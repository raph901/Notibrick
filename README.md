# Mes notices 3D

**Vos notices de briques, en 3D, étape par étape.** Tournez le modèle, touchez une pièce pour voir où elle se pose, et construisez à plusieurs avec vos téléphones.

![Une étape de construction en 3D sur ordinateur](docs/images/ordinateur.png)

## Installer

1. Téléchargez **`Mes notices 3D - Windows.zip`** sur la page [Releases](../../releases/latest).
2. Faites un clic droit sur le ZIP, puis **Extraire tout**.
3. Ouvrez **`Commencer ici.html`** et suivez le guide.

Au premier lancement, un petit tutoriel vous montre tout en une minute.

| Système | État |
|---|---|
| Windows 10 et 11 (64 bits) | Prêt : fichier ZIP |
| Linux (Debian, Ubuntu, 64 bits) | Prêt : fichier `.deb` |
| iPhone et Android | Dans le navigateur, en rejoignant une partie ouverte sur l'ordinateur |
| Mac | Pas encore |

> **Windows affiche « Windows a protégé votre ordinateur » ?** L'application n'a pas de signature payante. Si vous l'avez bien téléchargée depuis cette page, cliquez sur **Informations complémentaires**, puis **Exécuter quand même**.

## Ce que l'application fait

- Elle montre chaque étape en 3D. On tourne, on zoome, on lève une pièce pour voir dessous.
- Elle rejoue la pose d'une pièce, en avant ou en arrière.
- Elle aide à préparer les pièces, à noter celles qui manquent et à reconnaître les couleurs proches.
- Elle garde votre progression toute seule.
- Elle marche sans Internet, sauf pour transformer une notice papier avec une IA en ligne.

<img src="docs/images/telephone.png" alt="La même étape sur un téléphone" width="260">

## Quels fichiers ouvrir ?

| Vous avez | Ce qu'il faut faire | IA nécessaire ? |
|---|---|---|
| Un fichier `.notice` | **Ajouter une notice** | Non |
| Un modèle Studio (`.io`) ou LDraw (`.ldr`, `.mpd`) | **Ajouter une notice** | Non |
| Une notice papier en PDF | **Ajouter une notice**, puis votre IA la transforme | Oui |

## Brancher une IA

Il en faut une **seulement** pour transformer un PDF en notice 3D. Dans l'application, cliquez sur **Mon IA**, dites ce que vous avez, et suivez les écrans.

![L'écran Mon IA et ses quatre choix](docs/images/mon-ia.png)

### J'ai un abonnement Claude (le plus simple)

Pas de clé à créer.

1. Installez [l'application Claude](https://claude.ai/download) et connectez-vous.
2. Ouvrez Mes notices 3D une première fois.
3. Cliquez sur **Mon IA**, **J'ai Claude**, puis **Installer dans Claude**.
4. Claude s'ouvre : cliquez sur **Installer**.
5. Choisissez votre PDF, copiez la demande que l'application prépare, et collez-la dans Claude.

Rien ne s'ouvre ? Dans Claude : **Paramètres**, **Application de bureau**, **Extensions : Gérer**, **Paramètres avancés**, **Installer une extension**. Choisissez le fichier `2 - Brancher Claude.mcpb` du ZIP.

### Je veux utiliser une clé (Claude, GPT ou Gemini)

Une clé est un code secret qui relie l'application à votre compte. Vous payez à l'usage chez le fournisseur : un abonnement Claude ou ChatGPT ne paie pas une clé.

| Fournisseur | Créer la clé | Elle commence par |
|---|---|---|
| Claude | [platform.claude.com/settings/keys](https://platform.claude.com/settings/keys) | `sk-ant-` |
| GPT | [platform.openai.com/api-keys](https://platform.openai.com/api-keys) | `sk-` |
| Gemini | [aistudio.google.com/apikey](https://aistudio.google.com/apikey) | |

Copiez la clé, puis dans l'application : **Mon IA**, **Je veux utiliser une clé**, collez-la, et cliquez sur **Vérifier ma clé**.

Votre clé reste sur votre ordinateur. Ne la montrez à personne et ne la mettez jamais sur GitHub.

### Une IA sur mon ordinateur

1. Installez [LM Studio](https://lmstudio.ai/) ou [Ollama](https://ollama.com/download).
2. Téléchargez un modèle qui voit les images (« Vision »).
3. Démarrez le serveur : dans LM Studio, **Developer**, puis **Start server**.
4. Dans l'application : **Mon IA**, **Une IA sur mon ordinateur**, **Chercher mon IA**.

C'est gratuit, mais il faut une bonne carte graphique, et le résultat est souvent moins juste.

### Claude Code, Codex ou un autre logiciel MCP

**Mon IA**, puis **Un autre logiciel** : l'application affiche la commande exacte à copier. Le serveur MCP est l'application elle-même, lancée avec `--mcp` (entrée et sortie standard).

## Avant de transformer un PDF

- Commencez par une petite notice. Une grande peut prendre des heures et coûter cher.
- L'IA peut se tromper. Chaque page est lue par deux agents et les étapes difficiles sont contrôlées deux fois, mais des erreurs peuvent rester.
- Le travail est enregistré au fur et à mesure : s'il s'arrête, il reprend au même endroit.
- N'utilisez que des notices que vous avez le droit d'utiliser.

## Construire à plusieurs

1. Ouvrez une notice sur l'ordinateur, puis **Outils**, **Construire à plusieurs**.
2. Vos amis scannent le QR code avec leur téléphone. Ils n'ont rien à installer.
3. Chacun construit sa partie, puis vous assemblez.

Tous les appareils doivent être sur la même box ou le même Wi-Fi. Si la page reste blanche, acceptez la demande du pare-feu Windows et évitez le Wi-Fi « invité ».

## Un problème ?

| Problème | Solution |
|---|---|
| Claude dit qu'il ne trouve pas `mes-notices-3d` | Fermez Claude complètement, rouvrez-le. Sinon, installez de nouveau l'extension. |
| « Claude a une ancienne version » | **Mon IA**, puis **Mettre à jour dans Claude**. |
| « L'IA refuse votre clé » | Copiez la clé de nouveau, en entier. Vérifiez qu'il vous reste du crédit. |
| L'IA s'est arrêtée | Limite atteinte. Relancez plus tard : elle continue. |
| Une étape est fausse | Ouvrez le projet, **Changer quelque chose dans une étape**, et décrivez l'erreur. |

Sinon, ouvrez une [issue](../../issues) avec une capture d'écran et le numéro de l'étape. Effacez votre clé si elle est visible.

## Vie privée

Rien n'est envoyé sur Internet, sauf si vous branchez une IA en ligne : les pages de la notice choisie partent alors chez elle. Vos notices et votre progression restent sur votre ordinateur.

## Pour les développeurs

Application en Rust avec Tauri 2, affichage avec three.js. Il faut [Rust](https://rustup.rs) et les [outils demandés par Tauri](https://tauri.app/start/prerequisites/).

```sh
npm i -g @tauri-apps/cli@2
cd app/src-tauri
cargo test --release --lib
tauri build
```

Le détail des fichiers est dans [docs/developper.md](docs/developper.md).

## Merci à

- [LDraw.org](https://www.ldraw.org) : formes des pièces (LDraw Parts Library, CC BY 2.0, fichiers allégés). Auteurs : [`auteurs.txt`](app/src-tauri/donnees/auteurs.txt).
- [three.js](https://threejs.org) (MIT), [PDF.js](https://mozilla.github.io/pdf.js/) (Apache 2.0), [Tauri](https://tauri.app) (MIT ou Apache 2.0), polices Red Hat (SIL OFL).

LEGO® est une marque du groupe LEGO, qui n'approuve ni ne sponsorise ce projet. Studio est un logiciel de BrickLink. Aucune notice officielle n'est fournie ici.

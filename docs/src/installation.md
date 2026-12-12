# Installation

Vous pouvez installer **RustAgent** directement à partir des binaires publiés sur GitHub Releases, ou le compiler depuis les sources.

---

## Option 1 — Télécharger un binaire précompilé (recommandé)

Rendez-vous sur la page [GitHub Releases](https://github.com/AxelGiff/rustagent/releases) et téléchargez le fichier correspondant à votre système :

### Windows (`.exe` portable)

1. Téléchargez **`rust-agent.exe`**.
2. Placez-le dans le dossier de votre choix et double-cliquez dessus pour lancer l'application (aucune installation requise).

> **Alerte Windows Defender SmartScreen (« Windows a protégé votre ordinateur »)**
>
> Comme l'exécutable n'est pas encore signé avec un certificat Authenticode, Windows affiche un écran de protection au premier lancement :
> 1. Cliquez sur **Informations complémentaires**.
> 2. Cliquez sur **Exécuter quand même**.
>
> *Alternative* : clic droit sur `rust-agent.exe` → **Propriétés** → cochez **Débloquer** → **OK**.

### macOS (`.dmg`)

1. Téléchargez **`Rust-Agent.dmg`**.
2. Ouvrez l'image disque et glissez **`Rust Agent.app`** dans le dossier **Applications**.

> **Alerte macOS Gatekeeper**
>
> Si macOS bloque l'ouverture d'un développeur non identifié au premier lancement : faites un **clic droit** (ou Ctrl+clic) sur `Rust Agent.app` → **Ouvrir** → confirmez **Ouvrir**.

### Linux — Debian / Ubuntu (`.deb`)

1. Téléchargez le paquet **`.deb`** (ex. `rust-agent_1.0.0_amd64.deb`).
2. Installez-le avec `apt` :

```bash
sudo apt install ./rust-agent_*.deb
```

---

## Option 2 — Compiler depuis les sources

### Prérequis

1. **Rust 1.85 minimum** (le manifeste cible `edition = "2024"`) via [rustup](https://rustup.rs/) :

```bash
rustup update stable
```

2. **Dépendances natives de Freya** :
   - Sur **Ubuntu / Debian** :

```bash
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxdo-dev libssl-dev
```

   - Pour les autres plateformes, consultez la [documentation Freya](https://github.com/marc2332/freya).

### Compilation

```bash
git clone https://github.com/AxelGiff/rustagent.git
cd rustagent
cargo build --release
```

Le binaire optimisé est produit dans `target/release/rust-agent` (ou `target/release/rust-agent.exe` sous Windows). Pour lancer en mode développement :

```bash
cargo run
```

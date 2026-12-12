# FAQ et dépannage

| Problème | Solution |
| --- | --- |
| **Windows affiche « Windows a protégé votre ordinateur » (SmartScreen) au lancement de `rust-agent.exe`** | L'exécutable n'est pas encore signé numériquement. Cliquez sur **Informations complémentaires** → **Exécuter quand même**, ou faites un clic droit → **Propriétés** → **Débloquer**. |
| **macOS refuse d'ouvrir `Rust Agent.app`** | Faites un **clic droit** (ou Ctrl+clic) sur l'application → **Ouvrir** → confirmez **Ouvrir** pour autoriser l'application via Gatekeeper. |
| **« Clé API manquante » au démarrage** | Configurez `ALBERT_API_KEY` en variable d'environnement, dans `config.toml` ou via le panneau **Paramètres**. Voir [Configuration](./configuration.md). |
| **« `rustc 1.xx` trouvé, `1.85+` requis »** | Le projet utilise Rust `edition = "2024"`. Mettez à jour votre chaîne d'outils avec `rustup update stable`. |
| **La compilation échoue sur Linux à cause des dépendances graphiques** | Installez les paquets de développement requis par Freya : `sudo apt-get install -y libgtk-3-dev libxdo-dev libssl-dev`. |
| **L'assistant ne répond pas** | Vérifiez votre connexion Internet, la validité de votre clé API Albert et le message d'erreur classifié affiché dans l'interface. |
| **Le terminal intégré ne parvient pas à lancer un langage** | Vérifiez que l'interpréteur ou le compilateur concerné (`python`, `node`, `gcc`, `rustc`, `go`, `javac`…) est bien installé et présent dans le `PATH`. |

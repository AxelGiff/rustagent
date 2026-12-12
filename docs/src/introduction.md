# RustAgent

**RustAgent** est une application de bureau native développée en Rust avec [Freya](https://github.com/marc2332/freya). Elle réunit dans une même fenêtre un **assistant de chat IA**, un **éditeur de code** avec coloration syntaxique, une **revue interactive de diffs** et un **terminal intégré**.

![Aperçu de RustAgent](./images/pres_readme.png)

## Ce que fait RustAgent

- **Chat IA en streaming** : adossé à l'API **Albert** du gouvernement français (compatible OpenAI), avec annulation, délais d'attente et reprise automatique sur erreur transitoire.
- **Mode Spec (Security by Design) & Quick Edit** : l'agent pose d'abord des questions d'architecture et de sécurité, rédige `plan.md`, puis implémente le code — ou exécute directement en mode rapide.
- **Revue de diffs avant écriture** : chaque création ou modification de fichier (`write_file`, `edit_file`, `write_plan`) passe par une revue visuelle ; rien n'est écrit sur disque sans votre validation.
- **Vérification automatique** : `verify_project` compile et teste le travail sur une copie temporaire isolée sans altérer votre espace de travail.
- **Sandbox des commandes** : les commandes destructrices sont bloquées, les commandes en lecture seule sont pré-approuvées et les autres exigent une confirmation explicite.

## Liens rapides

- [Téléchargements et Releases GitHub](https://github.com/AxelGiff/rustagent/releases)
- [Guide d'installation](./installation.md)
- [Configuration de la clé API](./configuration.md)
- [Code source sur GitHub](https://github.com/AxelGiff/rustagent)

## Licence et remerciements

Ce projet est distribué sous licence **MIT** — Copyright (c) 2026 **Salvatore DI DiO**.

Développé avec l'assistance de **DeepseekFlash** via l'**API Albert** de la [DINUM](https://www.numerique.gouv.fr/numerique-etat/dinum/) et inspiré par [CsAgent](https://github.com/artydev/csagent).

> **Avertissement** : RustAgent est un projet en développement actif fourni à titre de référence et d'expérimentation. Ne l'utilisez pas en production sans revue ni durcissement préalables.

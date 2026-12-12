# Architecture du projet

Le code source est organisé en modules thématiques dans `src/`. Les fichiers `src/api.rs` et `src/tools.rs` servent de façades stables ré-exportant leurs sous-modules.

```text
rustagent/
├── Cargo.toml / Cargo.lock      # Manifeste et verrouillage des dépendances
├── Makefile                     # Raccourcis (build, test, lint, fmt, release)
├── docs/                        # Documentation mdBook (GitHub Pages)
├── .github/workflows/           # CI (ci.yml), Release (release.yml), Docs (docs.yml)
├── assets/                      # Ressources d'empaquetage
└── src/
    ├── main.rs                  # Point d'entrée et composant racine Freya
    ├── agent.rs                 # Orchestration d'un tour d'agent et prompts système
    ├── config.rs                # Clé API (env / config.toml / UI) et validation
    │
    ├── api/
    │   ├── client.rs            # Client LLM racine
    │   ├── client/
    │   │   ├── agent_loop.rs    # Boucle non-streaming (legacy)
    │   │   ├── policy.rs        # Intention du tour, sélection d'outils, hygiène messages
    │   │   ├── sse.rs           # Accumulateur de flux SSE (texte, raisonnement, tools)
    │   │   └── stream_loop.rs   # Boucle d'agent en streaming
    │   ├── error.rs             # Classification des erreurs + backoff exponentiel
    │   ├── models.rs            # Récupération des modèles disponibles
    │   ├── parser.rs            # Historique de chat et réparation JSON tolérante
    │   ├── stream.rs            # Primitives de streaming et annulation
    │   └── types.rs             # DTO OpenAI / Albert
    │
    ├── tools/
    │   ├── approval.rs          # Canal et UI d'approbation des commandes
    │   ├── definitions.rs       # Schémas JSON des outils natifs
    │   ├── executor.rs          # Routeur d'exécution des outils
    │   ├── extract.rs           # Extraction tolérante de blocs/fichiers
    │   ├── fs.rs                # Opérations fichiers, exécution shell et sandbox
    │   ├── plan.rs              # Questions de spec, plans et instantané du projet
    │   ├── thinking.rs          # Filtrage des balises de raisonnement
    │   └── verify.rs            # Compilation/tests sur copie temporaire isolée
    │
    ├── views/                   # Composants UI Freya (chat, éditeur, diff, terminal, cockpit…)
    ├── diff.rs / myers.rs       # Calcul de diffs (algorithme de Myers via `similar`)
    ├── flow.rs                  # Règles métier (détection de langage, actions éditeur)
    ├── language.rs              # Grammaires tree-sitter et commandes d'exécution
    ├── file_tree.rs             # Modèle d'arborescence de fichiers
    ├── mcp.rs                   # Client MCP (Model Context Protocol — expérimental)
    ├── platform.rs              # Adaptation multiplateforme (Windows / macOS / Linux)
    ├── session.rs               # État de session (annulation, approbations, diffs)
    └── theme.rs / theme.json    # Chargement et palette de thème
```

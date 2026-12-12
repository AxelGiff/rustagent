# Outils de l'agent et sécurité

RustAgent repose sur des appels d'outils natifs (*function calling*) exécutés localement avec des garde-fous stricts.

---

## Les 10 outils natifs

| Outil | Rôle |
| --- | --- |
| `read_file` | Lit le contenu d'un fichier (avec support des plages de lignes). |
| `write_file` | Propose la création ou le remplacement d'un fichier via un **diff en attente**. |
| `edit_file` | Propose une modification ciblée sur un extrait existant (tolère les variations d'indentation et renvoie le contenu réel en cas d'échec pour correction immédiate). |
| `write_plan` | Rédige ou met à jour le fichier `plan.md` via la revue de diffs. |
| `list_directory` | Liste les fichiers et sous-dossiers d'un répertoire. |
| `search_files` | Recherche un motif dans les fichiers du projet. |
| `run_command` | Exécute une commande shell après filtrage par la politique sandbox. |
| `ask_spec_questions` | Pose des questions de cadrage (architecture, sécurité) en mode Spec. |
| `verify_project` | Compile et teste le projet sur une **copie temporaire** sans modifier les fichiers réels. |
| `update_tasks` | Met à jour la liste structurée des tâches suivies par l'agent. |

---

## Sandbox et approbation des commandes

Toute commande demandée via `run_command` passe par un filtre de sécurité :

1. **Commandes bloquées** : les commandes manifestement destructrices sont automatiquement refusées.
2. **Commandes pré-approuvées** : les commandes en lecture seule (inspection, versions d'outils, commandes `git` en lecture seule) s'exécutent sans interruption.
3. **Confirmation utilisateur** : toutes les autres commandes affichent une barre dédiée en bas de fenêtre avec trois choix :
   - **Exécuter** : autorise cette exécution précise ;
   - **Refuser** : bloque la commande et en informe l'agent ;
   - **Toujours autoriser (session)** : active l'auto-approbation pour la session en cours.

---

## Vérification isolée (`verify_project`)

Avant de clôturer une implémentation, l'agent peut invoquer `verify_project`. Cet outil crée une copie temporaire du projet (avec les modifications acceptées ou en cours) et lance la chaîne de vérification adaptée à la pile détectée (`cargo check`/`cargo test`, `npm run build`/`npm test`, `py_compile`, `go build`/`go test`, etc.) sans risquer de corrompre votre répertoire de travail.

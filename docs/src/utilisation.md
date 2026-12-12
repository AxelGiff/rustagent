# Interface et flux de travail

L'espace de travail de RustAgent est organisé autour de plusieurs zones complémentaires :

- **Explorateur de fichiers (à gauche)** : arborescence du projet avec bouton pour masquer/afficher le panneau latéral.
- **Zone centrale multi-vues** : onglet **Cockpit** épinglé (santé/compilation, cadrage `plan.md`, suivi du contexte et des tokens) ainsi que des onglets dynamiques **Éditeur** et **Diff**.
- **Terminal intégré (en bas au centre)** : plusieurs onglets de shell (`+`), réduction/agrandissement, effacement rapide et exécution directe du fichier ouvert.
- **Panneau de chat (à droite)** : discussion avec l'agent, sélection du modèle, indicateurs de contexte et contrôles de flux.

---

## Modes de l'agent

### Mode Spec (*Security by Design*)

Conçu pour les nouvelles fonctionnalités ou refactorings structurants :
1. L'agent pose d'abord des questions d'architecture et de sécurité via `ask_spec_questions`.
2. Il génère un plan détaillé dans `plan.md` (`write_plan`).
3. Il passe à l'implémentation étape par étape en s'appuyant sur ce cadrage.

### Mode Quick Edit

Conçu pour les corrections ciblées et demandes rapides : l'agent passe directement à l'exploration minimale, à l'édition et à la vérification.

---

## Cibler le contexte avec `@`

Dans la barre de prompt en bas à droite, vous pouvez cliquer sur **`+ Ajouter un contexte (@)`** ou taper **`@`** pour attacher des fichiers depuis l'explorateur sous forme de tags amovibles. L'agent reçoit ainsi directement les chemins ciblés sans devoir explorer tout le dépôt.

---

## Suivi de l'agent, plan de tâches et revue de diffs

1. **Tiroir Réflexion** : regroupe de manière compacte les appels d'outils (`read_file`, `search_files`, `list_directory`…) dédupliqués pour garder la conversation lisible.
2. **Liste de tâches (`update_tasks`)** : affiche l'avancement du plan en cours de manière repliable.
3. **Revue des fichiers modifiés** :
   - Les modifications proposées par l'agent sur le prompt courant sont regroupées dans une revue dédiée.
   - Vous pouvez inspecter chaque diff ligne par ligne et **accepter** ou **rejeter** avant toute écriture sur disque.
4. **Suivi du contexte** : le Cockpit affiche l'utilisation de la fenêtre de contexte et des tokens de la conversation courante.

---

## Actions de la barre d'outils

| Bouton | Action |
| --- | --- |
| **Thème** | Bascule le thème visuel de l'application. |
| **Paramètres** | Ouvre la configuration (clé API, modèle, point de terminaison). |
| **Effacer le chat** | Réinitialise l'historique de conversation. |
| **Réinitialiser le terminal** | Termine et relance le shell intégré. |

# Configuration

RustAgent utilise par défaut le point de terminaison et le modèle suivants (définis dans `src/agent.rs`) :

- **Point de terminaison** : `https://albert.api.etalab.gouv.fr/v1`
- **Modèle par défaut** : `deepseek-v4-flash`

Ces valeurs peuvent être personnalisées dans le fichier de configuration ou directement depuis le panneau **Paramètres** de l'interface.

---

## Configurer la clé API Albert

Une clé API est requise pour dialoguer avec l'assistant. Elle peut être fournie par **trois canaux**, classés par ordre de priorité décroissant :

### 1. Variable d'environnement `ALBERT_API_KEY` *(priorité la plus élevée)*

```bash
# Linux / macOS
export ALBERT_API_KEY="votre-cle-ici"
```

```powershell
# Windows (PowerShell — persistant pour votre session utilisateur)
setx ALBERT_API_KEY "votre-cle-ici"
```

### 2. Fichier de configuration `config.toml`

Le fichier est créé automatiquement dans le répertoire de configuration de votre système :

| Plateforme | Emplacement |
| --- | --- |
| **Linux** | `~/.config/rustagent/config.toml` |
| **macOS** | `~/Library/Application Support/rustagent/config.toml` |
| **Windows** | `%APPDATA%\rustagent\config.toml` |

### 3. Panneau Paramètres dans l'application

Cliquez sur le bouton **Paramètres** dans la barre d'outils pour saisir votre clé API, choisir le modèle actif ou modifier le point de terminaison, puis enregistrez.

---

## Validation et résilience réseau

- Au démarrage, RustAgent valide la présence de la clé et affiche un avertissement clair si elle est manquante ou invalide.
- Les erreurs d'API sont classifiées (authentification, limite de débit, réseau, délai d'attente, modèle) avec des messages exploitables.
- Les erreurs transitoires déclenchent des reprises automatiques avec backoff exponentiel et délais d'attente stricts afin que l'interface reste réactive.

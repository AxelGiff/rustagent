# Langages pris en charge

RustAgent intègre des grammaires **tree-sitter** pour la coloration syntaxique dans l'éditeur ainsi que la construction automatique des commandes d'exécution par plateforme (`src/language.rs`, `src/platform.rs`).

Les binaires compilés lors de l'exécution depuis l'éditeur sont écrits dans le répertoire temporaire du système.

| Langage | Extension | Commande d'exécution (indicative) |
| --- | --- | --- |
| **Python** | `.py` | `python <fichier>` (Windows) / `python3 <fichier>` (Unix) |
| **Rust** | `.rs` | `rustc <fichier> -o <tmp> && <tmp>` |
| **JavaScript** | `.js` | `node <fichier>` |
| **TypeScript** | `.ts` | `npx ts-node <fichier>` |
| **HTML** | `.html` | `start` (Windows) / `open` (macOS) / `xdg-open` (Linux) |
| **CSS** | `.css` | *(coloration syntaxique uniquement)* |
| **C** | `.c` | `gcc <fichier> -o <tmp> && <tmp>` |
| **C++** | `.cpp` | `g++ <fichier> -o <tmp> && <tmp>` |
| **Java** | `.java` | `javac <fichier> && java <classe>` |
| **Go** | `.go` | `go run <fichier>` |

> Assurez-vous que les compilateurs ou interpréteurs correspondants (`python`, `node`, `gcc`, `rustc`, `go`, `javac`…) sont installés et présents dans votre `PATH` pour exécuter du code depuis le terminal intégré.

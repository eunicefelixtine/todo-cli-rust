# Todo CLI

Une application de gestion de tâches **en ligne de commande**, écrite en Rust. Avec son dashboard coloré, ses statistiques et son suivi de série quotidienne, elle rend la gestion de tes tâches... presque amusante. ✨

## Fonctionnalités

- **Dashboard interactif** : tableau bordé, barre de progression, statistiques en temps réel
- **Priorités** : haute, moyenne, basse (`prio`)
- **Échéances** : dates limites avec alerte visuelle en cas de retard (`due`)
- **Catégories** pour organiser tes tâches (`cat`)
- **Recherche** dans les titres, catégories et ID (`search`)
- **Tri** par ID, priorité, échéance ou statut (`sort`)
- **Export** de ta liste en fichier Markdown (`export`)
- **Série quotidienne** : chaque jour avec au moins une tâche terminée fait grandir ton streak
- **Message de motivation** adapté à ton avancement

## Prérequis

- [Rust](https://www.rust-lang.org/tools/install) (rustc + cargo, version récente)

## Cloner et exécuter

```bash
# 1. Récupérer le projet
git clone https://github.com/eunicefelixtine/todo-cli-rust.git
cd todo-cli

# 2. Lancer l'application
cargo run
```

Au premier lancement, l'application te demande ton prénom. Tes tâches sont ensuite sauvegardées automatiquement dans `~/.local/share/todo-cli/tasks.json`.

> Si tu possédais un ancien fichier `tasks.json` dans le dossier du projet, il est migré automatiquement.

## Utilisation

| Commande | Description |
|----------|-------------|
| `add <titre>` | Ajouter une tâche |
| `do <id>` | Marquer comme terminée |
| `undo <id>` | Réactiver une tâche |
| `edit <id> <titre>` | Modifier le titre |
| `rm <id>` | Supprimer une tâche |
| `clean` | Supprimer les tâches terminées |
| `prio <id> <h\|m\|b>` | Changer la priorité |
| `due <id> <AAAA-MM-JJ>` | Fixer une échéance |
| `cat <id> <nom>` | Ajouter une catégorie |
| `search <terme>` | Rechercher |
| `all` | Afficher toutes les tâches |
| `sort <mode>` | Trier (id, prio, date, status) |
| `export` | Exporter en Markdown |
| `name <nouveau>` | Changer ton nom |
| `help` | Afficher l'aide |
| `exit` | Quitter |

## Structure du projet

```
todo-cli/
├── src/
│   ├── main.rs      # boucle interactive et commandes
│   ├── models.rs    # structures de données (Task, Priority, TodoData)
│   └── ui.rs        # rendu du dashboard
├── Cargo.toml
└── README.md
```

## Développement

```bash
cargo build   # compiler
cargo run     # lancer
cargo clippy  # vérifier la qualité du code
```

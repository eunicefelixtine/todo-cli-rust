mod models;
mod ui;

use colored::*;
use models::{Priority, Task, TodoData};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const OLD_FILE: &str = "tasks.json";

fn data_file_path() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("todo-cli").join("tasks.json")
}

fn load_data() -> TodoData {
    let path = data_file_path();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(data) = serde_json::from_str::<TodoData>(&content) {
                return data;
            }
        }
    }

    if Path::new(OLD_FILE).exists() {
        if let Ok(content) = fs::read_to_string(OLD_FILE) {
            if let Ok(data) = serde_json::from_str::<TodoData>(&content) {
                save_data(&data);
                let _ = fs::rename(OLD_FILE, "tasks.json.migrated");
                return data;
            }
            if let Ok(tasks) = serde_json::from_str::<Vec<Task>>(&content) {
                let data = TodoData {
                    user_name: "Utilisateur".to_string(),
                    tasks,
                };
                save_data(&data);
                let _ = fs::rename(OLD_FILE, "tasks.json.migrated");
                return data;
            }
        }
    }

    print!("{}", "👋 Comment tu t'appelles ? ".bold().cyan());
    io::stdout().flush().unwrap();
    let mut name = String::new();
    io::stdin()
        .read_line(&mut name)
        .expect("Erreur de lecture");
    let name = name.trim().to_string();
    let user_name = if name.is_empty() {
        "Utilisateur".to_string()
    } else {
        name
    };
    let data = TodoData::new(user_name);
    save_data(&data);
    data
}

fn save_data(data: &TodoData) {
    if let Some(dir) = data_file_path().parent() {
        let _ = fs::create_dir_all(dir);
    }
    let json = serde_json::to_string_pretty(data).expect("Erreur de sérialisation");
    fs::write(data_file_path(), json).expect("Impossible de sauvegarder le fichier");
}

fn split2(s: &str) -> (String, String) {
    let mut parts = s.splitn(2, ' ');
    let a = parts.next().unwrap_or("").trim().to_string();
    let b = parts.next().unwrap_or("").trim().to_string();
    (a, b)
}

fn find_task(tasks: &mut [Task], id: usize) -> Option<&mut Task> {
    tasks.iter_mut().find(|t| t.id == id)
}

fn parse_priority(s: &str) -> Option<Priority> {
    match s.to_lowercase().as_str() {
        "h" | "high" | "haute" | "1" => Some(Priority::High),
        "m" | "medium" | "moyenne" | "2" => Some(Priority::Medium),
        "l" | "low" | "basse" | "3" => Some(Priority::Low),
        _ => None,
    }
}

fn matches(t: &Task, f: &str) -> bool {
    let f = f.to_lowercase();
    t.title.to_lowercase().contains(&f)
        || t.category
            .as_deref()
            .unwrap_or("")
            .to_lowercase()
            .contains(&f)
        || format!("{}", t.id).contains(&f)
}

fn export_markdown(data: &TodoData) -> Result<String, String> {
    let mut md = String::new();
    md.push_str(&format!("# 🗂️  Tâches de {}\n\n", data.user_name));
    md.push_str(&format!(
        "_Généré le {} — {} / {} terminées_\n\n",
        chrono::Local::now().format("%d/%m/%Y %H:%M"),
        data.tasks.iter().filter(|t| t.completed).count(),
        data.tasks.len()
    ));
    md.push_str("| ID | Tâche | Statut | Priorité | Échéance | Catégorie |\n");
    md.push_str("|----|-------|--------|----------|----------|-----------|\n");
    let mut tasks: Vec<&Task> = data.tasks.iter().collect();
    tasks.sort_by_key(|t| t.id);
    for t in tasks {
        let statut = if t.completed { "✔ terminée" } else { "à faire" };
        let prio = match t.priority {
            Priority::High => "haute",
            Priority::Medium => "moyenne",
            Priority::Low => "basse",
        };
        let echeance = t
            .due_date
            .map(|d| d.format("%d/%m/%Y").to_string())
            .unwrap_or_else(|| "—".to_string());
        let cat = t.category.as_deref().unwrap_or("—");
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            t.id, t.title, statut, prio, echeance, cat
        ));
    }
    fs::write("todo-export.md", md).map_err(|e| e.to_string())?;
    Ok("todo-export.md".to_string())
}

fn main() {
    let mut data = load_data();
    let mut toast: Option<String> = None;
    let mut filter: Option<String> = None;

    loop {
        ui::clear_screen();

        let visible: Vec<&Task> = match &filter {
            Some(f) => data.tasks.iter().filter(|t| matches(t, f)).collect(),
            None => data.tasks.iter().collect(),
        };
        print!("{}", ui::render(&data, &visible, filter.as_deref()));
        if let Some(msg) = &toast {
            println!("\n  {}", msg);
        }

        print!("\n  {} ", "todo>".bold().magenta());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            toast = Some("⚠️  Erreur de lecture.".red().to_string());
            continue;
        }
        let input = input.trim();
        if input.is_empty() {
            toast = None;
            continue;
        }

        let mut parts = input.splitn(2, ' ');
        let command = parts.next().unwrap_or("").to_lowercase();
        let args = parts.next().unwrap_or("").trim();

        match command.as_str() {
            "add" | "ajouter" | "a" => {
                if args.is_empty() {
                    toast = Some("⚠️  Précise le titre : add <titre>".yellow().to_string());
                } else {
                    let next_id = data.tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                    data.tasks.push(Task::new(next_id, args.to_string()));
                    save_data(&data);
                    toast = Some(format!(
                        "✅ Tâche « {} » ajoutée !",
                        args.green().bold()
                    ));
                }
            }

            "do" | "done" | "fini" => match args.parse::<usize>() {
                Ok(id) => match find_task(&mut data.tasks, id) {
                    Some(t) => {
                        t.completed = true;
                        t.completed_at = Some(chrono::Local::now());
                        let title = t.title.clone();
                        save_data(&data);
                        toast = Some(format!(
                            "🎉 « {} » terminée. Bien joué !",
                            title.green().bold()
                        ));
                    }
                    None => toast = Some("⚠️  ID introuvable.".red().to_string()),
                },
                Err(_) => toast = Some("⚠️  Indique un ID valide : do <id>".yellow().to_string()),
            },

            "undo" | "revert" => match args.parse::<usize>() {
                Ok(id) => match find_task(&mut data.tasks, id) {
                    Some(t) => {
                        t.completed = false;
                        t.completed_at = None;
                        let title = t.title.clone();
                        save_data(&data);
                        toast = Some(format!(
                            "↩️  « {} » remise à faire.",
                            title.yellow().bold()
                        ));
                    }
                    None => toast = Some("⚠️  ID introuvable.".red().to_string()),
                },
                Err(_) => toast = Some("⚠️  Indique un ID valide : undo <id>".yellow().to_string()),
            },

            "edit" => {
                let (id_str, new_title) = split2(args);
                match id_str.parse::<usize>() {
                    Ok(id) => {
                        if new_title.is_empty() {
                            toast =
                                Some("⚠️  Précise le nouveau titre : edit <id> <titre>".yellow().to_string());
                        } else if let Some(t) = find_task(&mut data.tasks, id) {
                            t.title = new_title.clone();
                            save_data(&data);
                            toast = Some(format!(
                                "✏️  Tâche {} modifiée.",
                                id.to_string().cyan().bold()
                            ));
                        } else {
                            toast = Some("⚠️  ID introuvable.".red().to_string());
                        }
                    }
                    Err(_) => toast =
                        Some("⚠️  Format invalide : edit <id> <titre>".yellow().to_string()),
                }
            }

            "rm" | "delete" | "supprimer" => match args.parse::<usize>() {
                Ok(id) => {
                    let before = data.tasks.len();
                    data.tasks.retain(|t| t.id != id);
                    if data.tasks.len() < before {
                        save_data(&data);
                        toast = Some(format!(
                            "🗑️  Tâche {} supprimée.",
                            id.to_string().red().bold()
                        ));
                    } else {
                        toast = Some("⚠️  ID introuvable.".red().to_string());
                    }
                }
                Err(_) => toast = Some("⚠️  Indique un ID valide : rm <id>".yellow().to_string()),
            },

            "clean" | "clear" | "purge" => {
                let before = data.tasks.len();
                data.tasks.retain(|t| !t.completed);
                let removed = before - data.tasks.len();
                save_data(&data);
                toast = if removed > 0 {
                    Some(format!("🧹 {} tâche(s) terminée(s) purgée(s).", removed))
                } else {
                    Some("✨ Rien à purger, tout est en cours !".bright_black().to_string())
                };
            }

            "prio" | "priority" => {
                let (id_str, p) = split2(args);
                match id_str.parse::<usize>() {
                    Ok(id) => match parse_priority(&p) {
                        Some(prio) => match find_task(&mut data.tasks, id) {
                            Some(t) => {
                                t.priority = prio;
                                save_data(&data);
                                toast = Some(format!(
                                    "🎚️  Priorité de la tâche {} mise à jour.",
                                    id.to_string().cyan().bold()
                                ));
                            }
                            None => toast = Some("⚠️  ID introuvable.".red().to_string()),
                        },
                        None => toast = Some(
                            "⚠️  Priorité invalide : h (haute), m (moyenne), b (basse)"
                                .yellow()
                                .to_string(),
                        ),
                    },
                    Err(_) => toast =
                        Some("⚠️  Format invalide : prio <id> <h|m|b>".yellow().to_string()),
                }
            }

            "due" | "echeance" => {
                let (id_str, p) = split2(args);
                match id_str.parse::<usize>() {
                    Ok(id) => match find_task(&mut data.tasks, id) {
                        Some(t) => {
                            if p == "clear" || p == "none" {
                                t.due_date = None;
                                save_data(&data);
                                toast = Some("⏰  Échéance retirée.".bright_black().to_string());
                            } else {
                                match chrono::NaiveDate::parse_from_str(&p, "%Y-%m-%d") {
                                    Ok(d) => {
                                        t.due_date = Some(d);
                                        save_data(&data);
                                        toast = Some(format!(
                                            "📅  Échéance fixée au {}.",
                                            d.format("%d/%m/%Y").to_string().cyan().bold()
                                        ));
                                    }
                                    Err(_) => toast = Some(
                                        "⚠️  Date invalide (format AAAA-MM-JJ, ex: due 1 2026-12-31)"
                                            .yellow()
                                            .to_string(),
                                    ),
                                }
                            }
                        }
                        None => toast = Some("⚠️  ID introuvable.".red().to_string()),
                    },
                    Err(_) => toast =
                        Some("⚠️  Format invalide : due <id> <AAAA-MM-JJ>".yellow().to_string()),
                }
            }

            "cat" | "categorie" | "tag" => {
                let (id_str, c) = split2(args);
                match id_str.parse::<usize>() {
                    Ok(id) => match find_task(&mut data.tasks, id) {
                        Some(t) => {
                            if c == "clear" || c == "none" {
                                t.category = None;
                                save_data(&data);
                                toast = Some("🏷️  Catégorie retirée.".bright_black().to_string());
                            } else if c.is_empty() {
                                toast = Some("⚠️  Précise une catégorie : cat <id> <nom>".yellow().to_string());
                            } else {
                                t.category = Some(c.clone());
                                save_data(&data);
                                toast = Some(format!(
                                    "🏷️  Catégorie « {} » ajoutée.",
                                    c.cyan().bold()
                                ));
                            }
                        }
                        None => toast = Some("⚠️  ID introuvable.".red().to_string()),
                    },
                    Err(_) => toast =
                        Some("⚠️  Format invalide : cat <id> <nom>".yellow().to_string()),
                }
            }

            "search" | "recherche" | "find" => {
                if args.is_empty() {
                    toast = Some("⚠️  Précise un terme : search <terme>".yellow().to_string());
                } else {
                    filter = Some(args.to_string());
                }
            }

            "all" | "showall" | "tout" => {
                filter = None;
            }

            "sort" | "trier" => {
                match args {
                    "id" => data.tasks.sort_by_key(|t| t.id),
                    "prio" | "priority" => data.tasks.sort_by(|a, b| {
                        a.priority
                            .cmp(&b.priority)
                            .then_with(|| {
                                a.due_date
                                    .unwrap_or(chrono::NaiveDate::MAX)
                                    .cmp(&b.due_date.unwrap_or(chrono::NaiveDate::MAX))
                            })
                            .then_with(|| a.id.cmp(&b.id))
                    }),
                    "date" | "due" => data.tasks.sort_by(|a, b| {
                        a.due_date
                            .unwrap_or(chrono::NaiveDate::MAX)
                            .cmp(&b.due_date.unwrap_or(chrono::NaiveDate::MAX))
                            .then_with(|| a.priority.cmp(&b.priority))
                            .then_with(|| a.id.cmp(&b.id))
                    }),
                    "status" | "statut" => data.tasks.sort_by(|a, b| {
                        a.completed
                            .cmp(&b.completed)
                            .then_with(|| a.priority.cmp(&b.priority))
                            .then_with(|| a.id.cmp(&b.id))
                    }),
                    _ => {
                        toast = Some(
                            "⚠️  Mode inconnu : id | prio | date | status".yellow().to_string(),
                        );
                        filter = None;
                        continue;
                    }
                }
                save_data(&data);
                toast = Some(format!(
                    "↕️  Liste triée (mode « {} »).",
                    args.cyan().bold()
                ));
            }

            "export" | "exporter" => match export_markdown(&data) {
                Ok(file) => toast = Some(format!("📤 Exporté dans « {} » !", file.green().bold())),
                Err(e) => toast = Some(format!("⚠️  Échec de l'export : {}", e.red())),
            },

            "name" | "rename" | "nom" => {
                if args.is_empty() {
                    toast = Some("⚠️  Précise un nom : name <nom>".yellow().to_string());
                } else {
                    data.user_name = args.to_string();
                    save_data(&data);
                    toast = Some(format!("🙋  Nom mis à jour : {}", args.cyan().bold()));
                }
            }

            "help" | "aide" | "?" => {
                toast = Some("L'aide est affichée juste au-dessus 👆".bright_black().to_string());
            }

            "exit" | "quit" | "q" | "quitter" => {
                println!("\n  👋  À bientôt, {} !", data.user_name.green().bold());
                break;
            }

            _ => {
                toast = Some(
                    "❓  Commande inconnue. Tape « help » si besoin.".red().to_string(),
                );
            }
        }

        if command != "search" {
            filter = None;
        }
    }
}

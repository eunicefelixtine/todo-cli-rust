mod models;

use models::Task;
use colored::*;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

const FILE_PATH: &str = "tasks.json";

fn load_tasks() -> Vec<Task> {
    if !Path::new(FILE_PATH).exists() {
        return Vec::new();
    }
    let mut file = File::open(FILE_PATH).unwrap_or_else(|_| panic!("Impossible d'ouvrir {}", FILE_PATH));
    let mut content = String::new();
    file.read_to_string(&mut content).unwrap_or(0);
    serde_json::from_str(&content).unwrap_or_else(|_| Vec::new())
}

fn save_tasks(tasks: &[Task]) {
    let json = serde_json::to_string_pretty(tasks).expect("Erreur de sérialisation");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(FILE_PATH)
        .expect("Impossible de sauvegarder le fichier");
    file.write_all(json.as_bytes()).expect("Erreur d'écriture");
}

fn display_dashboard(tasks: &[Task]) {
    // Efface le terminal pour garder un rendu propre
    print!("\x1B[2J\x1B[1;1H");

    println!("{}", "==================================================".bold().blue());
    println!("{}", "                 MON TODO DASHBOARD               ".bold().cyan());
    println!("{}", "==================================================".bold().blue());

    if tasks.is_empty() {
        println!("\n  {}", "Aucune tâche pour le moment. Ajoute-en une !".yellow());
    } else {
        println!("\n  {}   {}   {}", "ID".bold(), "STATUT".bold(), "DESCRIPTION".bold());
        println!("  ----------------------------------------------");
        for task in tasks {
            let status = if task.completed {
                "[✔]".green().bold()
            } else {
                "[ ]".yellow().bold()
            };
            println!("  {:2}   {}    {}", task.id, status, task.title);
        }
    }

    println!("\n{}", "--------------------------------------------------".bright_black());
    println!("{}", "COMMANDES DISPONIBLES :".bold().magenta());
    println!("  • {} <titre>   : Ajouter une tâche (ex: add Faire les courses)", "add".green());
    println!("  • {} <id>      : Marquer comme terminée (ex: do 1)", "do".green());
    println!("  • {} <id>      : Supprimer une tâche (ex: rm 2)", "rm".red());
    println!("  • {}          : Quitter l'application", "exit".bright_black());
    println!("{}", "--------------------------------------------------".bright_black());
}

fn main() {
    let mut tasks = load_tasks();

    loop {
        display_dashboard(&tasks);

        print!("\n{} ", "todo>".bold().cyan());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Erreur de lecture.");
            continue;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        // Découpage de la commande et des arguments
        let mut parts = input.splitn(2, ' ');
        let command = parts.next().unwrap_or("").to_lowercase();
        let args = parts.next().unwrap_or("").trim();

        match command.as_str() {
            "add" => {
                if args.is_empty() {
                    println!("{}", "⚠️ Précise le titre de la tâche (ex: add Acheter du pain)".yellow());
                } else {
                    let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
                    tasks.push(Task::new(next_id, args.to_string()));
                    save_tasks(&tasks);
                }
            }
            "do" | "complete" => {
                if let Ok(id) = args.parse::<usize>() {
                    if let Some(task) = tasks.iter_mut().find(|t| t.id == id) {
                        task.completed = true;
                        save_tasks(&tasks);
                    } else {
                        println!("{}", "⚠️ ID introuvable.".red());
                    }
                } else {
                    println!("{}", "⚠️ Indique un ID valide (ex: do 1)".yellow());
                }
            }
            "rm" | "delete" => {
                if let Ok(id) = args.parse::<usize>() {
                    let len_before = tasks.len();
                    tasks.retain(|t| t.id != id);
                    if tasks.len() < len_before {
                        save_tasks(&tasks);
                    } else {
                        println!("{}", "⚠️ ID introuvable.".red());
                    }
                } else {
                    println!("{}", "⚠️ Indique un ID valide (ex: rm 1)".yellow());
                }
            }
            "exit" | "quit" | "q" => {
                println!("{}", "\nÀ bientôt ! 👋".green().bold());
                break;
            }
            _ => {
                println!("{}", "⚠️ Commande inconnue.".red());
            }
        }
    }
}

use crate::models::{Priority, Task, TodoData};
use chrono::{Datelike, Duration, Local, NaiveDate};
use colored::*;
use unicode_width::UnicodeWidthStr;

pub fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn ansi_strip(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for n in chars.by_ref() {
                if n == 'm' || n.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn boxed(lines: &[String]) -> String {
    let width = lines.iter().map(|l| ansi_strip(l).width()).max().unwrap_or(0);
    let mut out = String::new();
    out.push_str(&format!("╭{}╮\n", "─".repeat(width + 2)));
    for line in lines {
        let pad = width - ansi_strip(line).width();
        out.push_str(&format!("│ {}{}│\n", line, " ".repeat(pad + 1)));
    }
    out.push_str(&format!("╰{}╯", "─".repeat(width + 2)));
    out
}

fn progress_bar(pct: f64) -> String {
    let width = 24;
    let filled = ((pct / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
    let empty = width - filled;
    let mut s = String::new();
    s.push_str(&"█".repeat(filled).green().to_string());
    s.push_str(&"░".repeat(empty).bright_black().to_string());
    s
}

pub fn separator() -> String {
    let width = terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(80);
    "═".repeat(width).bright_black().to_string()
}

pub fn action_box(title: &str, message: &str) -> String {
    let mut lines = vec![format!("  {}", title.bold().cyan())];
    for l in message.lines() {
        lines.push(format!("  {}", l));
    }
    boxed(&lines)
}

pub fn streak_days(tasks: &[Task]) -> u32 {
    let mut days: Vec<NaiveDate> = tasks
        .iter()
        .filter(|t| t.completed)
        .filter_map(|t| t.completed_at)
        .map(|dt| dt.date_naive())
        .collect();
    days.sort_unstable();
    days.dedup();
    let today = Local::now().date_naive();
    let mut cursor = if days.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut streak = 0;
    while days.contains(&cursor) {
        streak += 1;
        cursor -= Duration::days(1);
    }
    streak
}

fn motivation(pct: f64, total: usize) -> String {
    if total == 0 {
        "Commence par ta première tâche ! 🚀".to_string()
    } else if pct == 100.0 {
        "Tout est terminé. Bravo ! 🏆".to_string()
    } else if pct >= 60.0 {
        "Excellent rythme, continue comme ça ! 💪".to_string()
    } else if pct >= 30.0 {
        "Bon début, chaque pas compte ! 🌱".to_string()
    } else {
        "Allez, un petit effort et c'est parti ! ⚡".to_string()
    }
}

fn header_box(data: &TodoData) -> String {
    let total = data.tasks.len();
    let done = data.tasks.iter().filter(|t| t.completed).count();
    let pct = if total == 0 {
        0.0
    } else {
        done as f64 / total as f64 * 100.0
    };
    let today = Local::now().date_naive();
    let done_today = data
        .tasks
        .iter()
        .filter(|t| t.completed)
        .filter_map(|t| t.completed_at)
        .filter(|d| d.date_naive() == today)
        .count();
    let overdue = data
        .tasks
        .iter()
        .filter(|t| !t.completed)
        .filter_map(|t| t.due_date)
        .filter(|d| *d < today)
        .count();
    let streak = streak_days(&data.tasks);

    let next = data
        .tasks
        .iter()
        .filter(|t| !t.completed)
        .filter_map(|t| t.due_date.map(|d| (d, t.title.clone())))
        .min();

    let mut lines = vec![
        format!("  {}  T O D O   D A S H B O A R D", "🗂️"),
        String::new(),
        format!(
            "  {}  Bonjour, {} !",
            "👋",
            data.user_name.bold().cyan()
        ),
        String::new(),
        format!(
            "  {}  {} / {} terminées   {}",
            "✅",
            done.to_string().green().bold(),
            total,
            format!("({:.0} %)", pct).magenta().bold()
        ),
    ];
    let bar = progress_bar(pct);
    lines.push(format!("      {}   {:.0} %", bar, pct));
    lines.push(String::new());
    lines.push(format!(
        "  {}  Streak: {} j   ⏰ En retard: {}   🎯 Aujourd'hui: {}",
        "🔥",
        streak.to_string().yellow().bold(),
        overdue.to_string().red().bold(),
        done_today.to_string().green().bold()
    ));
    if let Some((date, title)) = next {
        lines.push(format!(
            "  {}  Prochaine échéance : {} — {}",
            "⏳",
            date.format("%d/%m/%Y"),
            title
        ));
    }
    boxed(&lines)
}

fn motivation_box(data: &TodoData) -> String {
    let total = data.tasks.len();
    let done = data.tasks.iter().filter(|t| t.completed).count();
    let pct = if total == 0 {
        0.0
    } else {
        done as f64 / total as f64 * 100.0
    };
    boxed(&[format!("  {}", motivation(pct, total))])
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        s.to_string()
    } else {
        let cut: String = chars[..max.saturating_sub(3)].iter().collect();
        format!("{}…", cut)
    }
}

fn task_row(t: &Task) -> String {
    let status = if t.completed {
        format!("{:<6}", "[✔]").green().bold().to_string()
    } else {
        format!("{:<6}", "[ ]").yellow().bold().to_string()
    };

    let prio = match t.priority {
        Priority::High => format!("{:<8}", "HAUTE").red().bold().to_string(),
        Priority::Medium => format!("{:<8}", "MOYENNE").yellow().to_string(),
        Priority::Low => format!("{:<8}", "BASSE").green().to_string(),
    };

    let due = match t.due_date {
        Some(d) => {
            let label = format!("{:02}/{:02}/{:04}", d.day(), d.month(), d.year());
            let today = Local::now().date_naive();
            if !t.completed && d < today {
                format!("{:<11}", label).red().bold().to_string()
            } else {
                format!("{:<11}", label).bright_black().to_string()
            }
        }
        None => format!("{:<11}", "—").bright_black().to_string(),
    };

    let cat = match &t.category {
        Some(c) if !c.is_empty() => format!("{:<10}", truncate(c, 10)).cyan().to_string(),
        _ => format!("{:<10}", "—").bright_black().to_string(),
    };

    let title = truncate(&t.title, 36);
    let title = if t.completed {
        format!("{:<36}", title).strikethrough().dimmed().to_string()
    } else {
        format!("{:<36}", title).white().to_string()
    };

    format!(
        "  {:>5}  {}  {}  {}  {}  {}",
        t.id.to_string().bold(),
        status,
        prio,
        due,
        cat,
        title
    )
}

fn task_box(tasks: &[&Task]) -> String {
    let mut lines: Vec<String> = Vec::new();

    if tasks.is_empty() {
        lines.push(format!(
            "  {}  Aucune tâche ici. Ajoute-en une avec « add <titre> » !",
            "🍃".to_string().yellow().bold()
        ));
    } else {
        let header = format!(
            "{:>5}  {:<6}  {:<8}  {:<11}  {:<10}  {:<36}",
            "ID", "STATUT", "PRIORITÉ", "ÉCHÉANCE", "CATÉGORIE", "TÂCHE"
        );
        lines.push(format!("  {}", header.bold().white()));
        let rule_len = ansi_strip(&header).width();
        lines.push(format!("  {}", "─".repeat(rule_len)));
        for t in tasks {
            lines.push(task_row(t));
        }
    }

    boxed(&lines)
}

fn help_box() -> String {
    let items: &[(&str, &str)] = &[
        ("add <titre>", "Ajouter une tâche"),
        ("do <id>", "Marquer comme terminée"),
        ("undo <id>", "Réactiver une tâche"),
        ("edit <id> <titre>", "Modifier le titre"),
        ("rm <id>", "Supprimer une tâche"),
        ("clean", "Supprimer les tâches terminées"),
        ("prio <id> <h|m|b>", "Changer la priorité"),
        ("due <id> <AAAA-MM-JJ>", "Fixer une échéance"),
        ("cat <id> <nom>", "Ajouter une catégorie"),
        ("sort <mode>", "Trier la liste (id, prio, date, status)"),
        ("export", "Exporter en Markdown"),
        ("name <nouveau>", "Changer ton nom"),
        ("help", "Afficher l'aide"),
        ("exit", "Quitter"),
    ];

    let mut lines = vec![format!("  {}", "COMMANDES".bold().white())];
    for (cmd, desc) in items {
        lines.push(format!(
            "  {}  {}{}",
            "▸".cyan(),
            format!("{:<26}", cmd).green().bold(),
            desc
        ));
    }
    boxed(&lines)
}

fn tip_box() -> String {
    let tips = [
        "Astuce : une échéance dépassée passe en rouge — priorise-la.",
        "Astuce : « sort date » te montre d'abord ce qui presse.",
        "Astuce : « export » crée un beau fichier Markdown partageable.",
        "Astuce : « prio h » met une tâche en tête de liste.",
        "Astuce : ta série « 🔥 » grandit chaque jour où tu finis une tâche !",
    ];
    let n = Local::now().ordinal() as usize;
    let tip = tips[n % tips.len()];
    boxed(&[format!("  {}  {}", "💡", tip.bright_black())])
}

pub fn render(data: &TodoData, tasks: &[&Task]) -> String {
    let mut out = String::new();
    out.push_str(&header_box(data));
    out.push('\n');
    out.push_str(&task_box(tasks));
    out.push('\n');
    out.push_str(&motivation_box(data));
    out.push('\n');
    out.push_str(&help_box());
    out.push('\n');
    out.push_str(&tip_box());
    out
}

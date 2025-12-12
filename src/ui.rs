use crate::app::{App, CurrentTab};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, Tabs},
};

pub fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(3), // Header
                Constraint::Min(0),    // Content
                Constraint::Length(3), // Footer
            ]
            .as_ref(),
        )
        .split(f.area());

    render_header(f, app, chunks[0]);

    match app.current_tab {
        CurrentTab::Home => render_home(f, app, chunks[1]),
        CurrentTab::Manager => render_manager(f, app, chunks[1]),
        CurrentTab::Insights => render_insights(f, app, chunks[1]),
    }

    render_footer(f, app, chunks[2]);

    // Modals
    match app.active_modal {
        crate::app::ActiveModal::AddRecord => render_add_record_modal(f, app),
        crate::app::ActiveModal::AddAccount => render_add_entity_modal(
            f,
            app,
            "Add Account",
            "Name;Type (e.g. checking, savings, credit)",
        ),
        crate::app::ActiveModal::AddCategory => {
            render_add_entity_modal(f, app, "Add Category", "Name;ParentID (optional)")
        }
        crate::app::ActiveModal::AddPerson => render_add_entity_modal(f, app, "Add Person", "Name"),
        crate::app::ActiveModal::None => {}
    }
}

fn render_add_entity_modal(f: &mut Frame, app: &App, title: &str, hint: &str) {
    let area = centered_rect(60, 20, f.area());
    f.render_widget(ratatui::widgets::Clear, area);

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .style(Style::default().bg(Color::Black));

    let content = Paragraph::new(format!(
        "Format: {}\n\nInput: {}\n\n(Enter to submit, Esc to cancel)",
        hint, app.input_buffer
    ))
    .block(block)
    .style(Style::default().fg(Color::White));

    f.render_widget(content, area);
}

fn render_add_record_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 20, f.area());
    f.render_widget(ratatui::widgets::Clear, area); // Clear background

    let block = Block::default()
        .title("Add Record")
        .borders(Borders::ALL)
        .style(Style::default().bg(Color::Black));

    let content = Paragraph::new(format!(
        "Enter record details (YYYY-MM-DD;Amount;Payee)\n\nInput: {}\n\n(Press Enter to submit, Esc to cancel)",
        app.input_buffer
    ))
    .block(block)
    .style(Style::default().fg(Color::White));

    f.render_widget(content, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = ["Home", "Manager", "Insights"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(Color::Green))))
        .collect();

    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("Bagels"))
        .select(match app.current_tab {
            CurrentTab::Home => 0,
            CurrentTab::Manager => 1,
            CurrentTab::Insights => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::DarkGray),
        );

    f.render_widget(tabs, area);
}

// ... existing render functions ...
// I will insert render_modal into the main ui function instead of replacing everything repeatedly.
// But wait, replace_file_content works on chunks. I'll fix the header first.

fn render_home(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Min(0)])
        .split(area);

    // Accounts Summary
    let account_names: Vec<String> = app
        .accounts
        .iter()
        .map(|a| format!("{} ({})", a.name, a.type_))
        .collect();
    let summary_text = match account_names.as_slice() {
        [] => "No accounts yet. Go to Manager > Accounts and press 'a' to add.".to_string(),
        _ => account_names.join(" | "),
    };
    let summary = Paragraph::new(summary_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Accounts Summary"),
        )
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(summary, chunks[0]);

    // Records Table
    let header_cells = ["Date", "Payee", "Note", "Amount"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Red)));
    let header = Row::new(header_cells).style(Style::default().bg(Color::Blue));

    let rows = app.recent_records.iter().map(|(record, splits)| {
        let total = splits.iter().map(|s| s.amount).sum::<i64>();
        let amount_str = format!("{:.2}", total as f64 / 100.0);
        let cells = vec![
            Cell::from(record.date.clone()),
            Cell::from(record.payee_id.map(|id| id.to_string()).unwrap_or_default()),
            Cell::from(record.note.clone().unwrap_or_default()),
            Cell::from(amount_str),
        ];
        Row::new(cells)
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(20),
            Constraint::Min(10),
            Constraint::Length(10),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Recent Records"),
    );

    f.render_widget(t, chunks[1]);
}

fn render_manager(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Sub-tabs
    let sub_titles: Vec<Line> = ["Accounts", "Categories", "People"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(Color::Cyan))))
        .collect();

    let sub_tabs = Tabs::new(sub_titles)
        .block(Block::default().borders(Borders::ALL).title("Manager"))
        .select(match app.manager_sub_tab {
            crate::app::ManagerSubTab::Accounts => 0,
            crate::app::ManagerSubTab::Categories => 1,
            crate::app::ManagerSubTab::People => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::DarkGray),
        );
    f.render_widget(sub_tabs, chunks[0]);

    // Content based on sub-tab
    match app.manager_sub_tab {
        crate::app::ManagerSubTab::Accounts => render_accounts_list(f, app, chunks[1]),
        crate::app::ManagerSubTab::Categories => render_categories_list(f, app, chunks[1]),
        crate::app::ManagerSubTab::People => render_people_list(f, app, chunks[1]),
    }
}

fn render_accounts_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Type", "Active"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow)));
    let header = Row::new(header_cells).style(Style::default().bg(Color::Blue));

    let rows = app.accounts.iter().map(|acc| {
        let cells = vec![
            Cell::from(acc.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(acc.name.clone()),
            Cell::from(acc.type_.clone()),
            Cell::from(if acc.active { "Yes" } else { "No" }),
        ];
        Row::new(cells)
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Min(15),
            Constraint::Length(12),
            Constraint::Length(6),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL).title("Accounts"));

    f.render_widget(t, area);
}

fn render_categories_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Parent ID"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow)));
    let header = Row::new(header_cells).style(Style::default().bg(Color::Blue));

    let rows = app.categories.iter().map(|cat| {
        let cells = vec![
            Cell::from(cat.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(cat.name.clone()),
            Cell::from(cat.parent_id.map(|i| i.to_string()).unwrap_or_default()),
        ];
        Row::new(cells)
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Min(20),
            Constraint::Length(10),
        ],
    )
    .header(header)
    .block(Block::default().borders(Borders::ALL).title("Categories"));

    f.render_widget(t, area);
}

fn render_people_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow)));
    let header = Row::new(header_cells).style(Style::default().bg(Color::Blue));

    let rows = app.people.iter().map(|person| {
        let cells = vec![
            Cell::from(person.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(person.name.clone()),
        ];
        Row::new(cells)
    });

    let t = Table::new(rows, [Constraint::Length(5), Constraint::Min(20)])
        .header(header)
        .block(Block::default().borders(Borders::ALL).title("People"));

    f.render_widget(t, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let hints = match app.current_tab {
        CurrentTab::Home => "Tab: Switch View | n: New Record | q: Quit",
        CurrentTab::Manager => "Tab: Switch View | Shift+Tab: Sub-Tab | a: Add | q: Quit",
        CurrentTab::Insights => "Tab: Switch View | q: Quit",
    };
    let p = Paragraph::new(hints)
        .style(Style::default().fg(Color::Gray))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(p, area);
}

// Insights View
fn render_insights(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Title
            Constraint::Min(0),    // Chart
        ])
        .split(area);

    // Title
    let title = Paragraph::new("Spending by Category")
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL).title("Insights"));
    f.render_widget(title, chunks[0]);

    // Calculate spending per category
    let mut category_spending: std::collections::HashMap<String, i64> =
        std::collections::HashMap::new();
    for (_record, splits) in &app.recent_records {
        for split in splits {
            let cat_name = split
                .category_id
                .and_then(|id| app.categories.iter().find(|c| c.id == Some(id)))
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Uncategorized".to_string());
            *category_spending.entry(cat_name).or_insert(0) += split.amount.abs();
        }
    }

    // Convert to sorted vec
    let mut spending_vec: Vec<(String, i64)> = category_spending.into_iter().collect();
    spending_vec.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by amount descending

    // Find max for scaling
    let max_amount = spending_vec.iter().map(|(_, v)| *v).max().unwrap_or(1);

    // Render bar chart as text
    let bar_width = (chunks[1].width as usize).saturating_sub(30);
    let bar_lines: Vec<Line> = spending_vec
        .iter()
        .take(10) // Top 10 categories
        .map(|(name, amount)| {
            let bar_len = match max_amount {
                m if m > 0 => (*amount as usize * bar_width) / m as usize,
                _ => 0,
            };
            let bar = "█".repeat(bar_len);
            let amount_str = format!("{:.2}", *amount as f64 / 100.0);
            Line::from(vec![
                Span::styled(
                    format!("{:>15} ", name.chars().take(15).collect::<String>()),
                    Style::default().fg(Color::Cyan),
                ),
                Span::styled(bar, Style::default().fg(Color::Green)),
                Span::styled(
                    format!(" ${}", amount_str),
                    Style::default().fg(Color::White),
                ),
            ])
        })
        .collect();

    let chart_text = match bar_lines.len() {
        0 => Paragraph::new("No spending data yet. Add some records to see insights.")
            .style(Style::default().fg(Color::Gray)),
        _ => Paragraph::new(bar_lines),
    };

    let chart = chart_text.block(
        Block::default()
            .borders(Borders::ALL)
            .title("Top Categories"),
    );
    f.render_widget(chart, chunks[1]);
}

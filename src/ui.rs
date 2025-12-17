use crate::app::{ActiveModal, App, CurrentTab, InsightsSubTab, ManagerSubTab};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Padding, Paragraph, Row, Table, Tabs},
};
use std::collections::HashMap;

/// Top-level UI entry point. Renders the whole TUI given the frame and application state.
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

    // Modals overlay (render on top)
    match app.active_modal {
        ActiveModal::AddRecord => render_add_record_modal(f, app),
        ActiveModal::AddAccount => render_add_entity_modal(
            f,
            app,
            "Add Account",
            "Name;Type (e.g. checking, savings, credit)",
        ),
        ActiveModal::AddCategory => {
            render_add_entity_modal(f, app, "Add Category", "Name;ParentID (optional)")
        }
        ActiveModal::AddPerson => render_add_entity_modal(f, app, "Add Person", "Name"),
        ActiveModal::AddBudget => render_add_entity_modal(
            f,
            app,
            "Add Budget",
            "Name;CategoryID(optional);Amount(in cents);Period(monthly|weekly|yearly)",
        ),
        ActiveModal::None => {}
    }

    // Import modal overlay (independent from active_modal)
    if app.import_state.is_some() {
        render_import_modal(f, app);
    }
}

fn render_add_entity_modal(f: &mut Frame, app: &App, title: &str, hint: &str) {
    let area = centered_rect(60, 40, f.area()); // Increased height for search results
    f.render_widget(Clear, area);

    // Use red border for error state, otherwise use theme border
    let border_color = match app.has_validation_error() {
        true => app.theme.error(),
        false => app.theme.border(),
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.background()).fg(border_color));

    let mut lines = vec![];

    // Show validation error first if present
    if let Some(error_msg) = &app.validation_error {
        lines.push(Line::from(vec![Span::styled(
            format!("✗ Error: {}", error_msg),
            Style::default()
                .fg(app.theme.error())
                .add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(vec![
        Span::styled("Format: ", Style::default().fg(app.theme.info())),
        Span::raw(hint),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Input: ", Style::default().fg(app.theme.info())),
        Span::raw(app.input_buffer.clone()),
    ]));

    // Add search results if available
    if !app.search_results.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Search Results (↑↓ to select, Enter to confirm):",
            Style::default().fg(app.theme.success()),
        )]));

        for (idx, result) in app.search_results.iter().enumerate() {
            let selected = idx == app.search_selected_index;
            let name = match result {
                crate::app::SearchResult::Category(cat) => cat.name.clone(),
                crate::app::SearchResult::Account(acc) => acc.name.clone(),
                crate::app::SearchResult::Person(per) => per.name.clone(),
            };

            let line_style = match selected {
                true => Style::default()
                    .bg(app.theme.primary_active())
                    .fg(app.theme.background()),
                false => Style::default().fg(app.theme.foreground()),
            };

            let marker = match selected {
                true => "▸ ",
                false => "  ",
            };
            lines.push(Line::from(vec![Span::styled(
                format!("{}{}", marker, name),
                line_style,
            )]));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "(Enter to submit, Esc to cancel)",
        Style::default().fg(app.theme.muted_foreground()),
    )]));

    let content = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(app.theme.foreground()));

    f.render_widget(content, area);
}

fn render_add_record_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 25, f.area());
    f.render_widget(Clear, area); // Clear background

    // Use red border for error state, otherwise use theme border
    let border_color = match app.has_validation_error() {
        true => app.theme.error(),
        false => app.theme.border(),
    };

    let block = Block::default()
        .title("Add Record")
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.background()).fg(border_color));

    let mut lines = vec![];

    // Show validation error first if present
    if let Some(error_msg) = &app.validation_error {
        lines.push(Line::from(vec![Span::styled(
            format!("✗ Error: {}", error_msg),
            Style::default()
                .fg(app.theme.error())
                .add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(vec![
        Span::styled("Format: ", Style::default().fg(app.theme.info())),
        Span::raw("YYYY-MM-DD;Amount;Note(optional)"),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Input: ", Style::default().fg(app.theme.info())),
        Span::raw(app.input_buffer.clone()),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "(Enter to submit, Esc to cancel)",
        Style::default().fg(app.theme.muted_foreground()),
    )]));

    let content = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(app.theme.foreground()));

    f.render_widget(content, area);
}

/// Returns a centered rectangular area occupying percent_x by percent_y of the passed Rect.
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    // Vertical split: top margin, popup height, bottom margin
    let vertical = Layout::default()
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

    // Horizontal split of the middle vertical chunk
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(vertical[1]);

    // Return the centered rect
    horizontal[1]
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = ["Home", "Manager", "Insights"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(app.theme.accent()))))
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Bagels")
                .style(Style::default().fg(app.theme.accent())),
        )
        .select(match app.current_tab {
            CurrentTab::Home => 0,
            CurrentTab::Manager => 1,
            CurrentTab::Insights => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(app.theme.primary_active())
                .fg(app.theme.background()),
        );

    f.render_widget(tabs, area);
}

fn render_home(f: &mut Frame, app: &App, area: Rect) {
    match &app.dashboard_data {
        Some(dashboard) => render_dashboard(f, app, dashboard, area),
        None => render_home_welcome(f, app, area),
    }
}

fn render_home_welcome(f: &mut Frame, app: &App, area: Rect) {
    let text = Paragraph::new("Loading dashboard... Press 'r' to refresh.")
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Dashboard")
                .style(Style::default().fg(app.theme.foreground())),
        )
        .style(Style::default().fg(app.theme.info()));
    f.render_widget(text, area);
}

fn render_dashboard(
    f: &mut Frame,
    app: &App,
    dashboard: &crate::models::DashboardData,
    area: Rect,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6), // Summary block
            Constraint::Length(7), // Top categories
            Constraint::Length(8), // Recent transactions
            Constraint::Min(2),    // Budget alerts
        ])
        .split(area);

    render_summary_block(f, app, dashboard, chunks[0]);
    render_top_categories_widget(f, app, dashboard, chunks[1]);
    render_recent_transactions_widget(f, app, dashboard, chunks[2]);
    render_budget_alerts_widget(f, app, dashboard, chunks[3]);
}

fn render_summary_block(
    f: &mut Frame,
    app: &App,
    dashboard: &crate::models::DashboardData,
    area: Rect,
) {
    let total_spent = format!("${:.2}", dashboard.total_spent as f64 / 100.0);
    let average = format!("${:.2}", dashboard.average_transaction as f64 / 100.0);

    let summary_text = vec![
        Line::from(vec![
            Span::styled(
                "Total Spent (This Month):  ",
                Style::default().fg(app.theme.muted_foreground()),
            ),
            Span::styled(&total_spent, Style::default().fg(app.theme.success())),
        ]),
        Line::from(vec![
            Span::styled(
                "Transaction Count:        ",
                Style::default().fg(app.theme.muted_foreground()),
            ),
            Span::styled(
                dashboard.transaction_count.to_string(),
                Style::default().fg(app.theme.info()),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "Average Per Transaction:  ",
                Style::default().fg(app.theme.muted_foreground()),
            ),
            Span::styled(&average, Style::default().fg(app.theme.info())),
        ]),
    ];

    let summary = Paragraph::new(summary_text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Financial Summary (This Month)")
                .style(Style::default().fg(app.theme.foreground())),
        )
        .style(Style::default().fg(app.theme.foreground()));

    f.render_widget(summary, area);
}

fn render_top_categories_widget(
    f: &mut Frame,
    app: &App,
    dashboard: &crate::models::DashboardData,
    area: Rect,
) {
    let mut lines = vec![];

    for (idx, (category, amount, percentage)) in dashboard.top_categories.iter().enumerate() {
        let idx_str = format!("{}.", idx + 1);
        let cat_name = &category.name;
        let amount_str = format!("${:.2}", *amount as f64 / 100.0);

        // Create a simple bar
        let bar_width = 20;
        let filled = ((percentage / 100.0) * bar_width as f32) as usize;
        let empty = bar_width - filled;
        let bar = format!("[{}{}]", "=".repeat(filled), " ".repeat(empty));

        let line = Line::from(vec![
            Span::styled(
                format!("{:2}", idx_str),
                Style::default().fg(app.theme.warning()),
            ),
            Span::raw(" "),
            Span::styled(
                format!("{:<15}", cat_name),
                Style::default().fg(app.theme.foreground()),
            ),
            Span::raw(" "),
            Span::styled(
                format!("{:>10}", amount_str),
                Style::default().fg(app.theme.success()),
            ),
            Span::raw(" "),
            Span::styled(bar, Style::default().fg(app.theme.accent())),
        ]);

        lines.push(line);
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No spending data",
            Style::default().fg(app.theme.muted_foreground()),
        )));
    }

    let categories = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Top 5 Spending Categories")
                .style(Style::default().fg(app.theme.foreground())),
        )
        .style(Style::default().fg(app.theme.foreground()));

    f.render_widget(categories, area);
}

fn render_recent_transactions_widget(
    f: &mut Frame,
    app: &App,
    dashboard: &crate::models::DashboardData,
    area: Rect,
) {
    let header_cells = ["Date", "Amount", "Category"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(app.theme.warning())));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(app.theme.secondary_active())
            .fg(app.theme.foreground()),
    );

    let rows = dashboard
        .recent_transactions
        .iter()
        .map(|(record, splits)| {
            let total = splits.iter().map(|s| s.amount.abs()).sum::<i64>();
            let amount_str = format!("${:.2}", total as f64 / 100.0);

            // Get first category from splits - just show placeholder for now
            let _category = splits.first().and_then(|s| s.category_id);
            let category = "Transaction".to_string();

            let cells = vec![
                Cell::from(record.date.clone()),
                Cell::from(amount_str),
                Cell::from(category),
            ];
            Row::new(cells).style(Style::default().fg(app.theme.foreground()))
        });

    let t = Table::new(
        rows,
        [
            Constraint::Length(12),
            Constraint::Length(12),
            Constraint::Min(10),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title("Recent Transactions")
            .style(Style::default().fg(app.theme.foreground())),
    );

    f.render_widget(t, area);
}

fn render_budget_alerts_widget(
    f: &mut Frame,
    app: &App,
    dashboard: &crate::models::DashboardData,
    area: Rect,
) {
    let mut lines = vec![];

    for alert in &dashboard.budget_alerts {
        let status_icon = match &alert.alert_type {
            crate::models::AlertType::OnTrack => "✓",
            crate::models::AlertType::Caution(_) => "⚡",
            crate::models::AlertType::Over(_) => "✗",
        };

        let status_color = match &alert.alert_type {
            crate::models::AlertType::OnTrack => app.theme.success(),
            crate::models::AlertType::Caution(_) => app.theme.warning(),
            crate::models::AlertType::Over(_) => app.theme.error(),
        };

        let message = match &alert.alert_type {
            crate::models::AlertType::OnTrack => {
                format!(
                    "{}: {:.0}% of budget used",
                    alert.category_name, alert.percentage
                )
            }
            crate::models::AlertType::Caution(_) => {
                format!(
                    "{}: {:.0}% of budget used (caution)",
                    alert.category_name, alert.percentage
                )
            }
            crate::models::AlertType::Over(over_amount) => {
                let over_str = format!("${:.2}", *over_amount as f64 / 100.0);
                format!("{}: OVER budget by {}", alert.category_name, over_str)
            }
        };

        let line = Line::from(vec![
            Span::styled(
                format!(" {} ", status_icon),
                Style::default().fg(status_color),
            ),
            Span::styled(message, Style::default().fg(status_color)),
        ]);

        lines.push(line);
    }

    if lines.is_empty() {
        lines.push(Line::from(Span::styled(
            "No budgets configured",
            Style::default().fg(app.theme.muted_foreground()),
        )));
    }

    let alerts = Paragraph::new(lines)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Budget Alerts")
                .style(Style::default().fg(app.theme.foreground())),
        )
        .style(Style::default().fg(app.theme.foreground()));

    f.render_widget(alerts, area);
}

fn render_manager(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Sub-tabs (include Budgets)
    let sub_titles: Vec<Line> = ["Accounts", "Categories", "People", "Budgets"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(app.theme.info()))))
        .collect();

    let sub_tabs = Tabs::new(sub_titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Manager")
                .style(Style::default().fg(app.theme.foreground())),
        )
        .select(match app.manager_sub_tab {
            ManagerSubTab::Accounts => 0,
            ManagerSubTab::Categories => 1,
            ManagerSubTab::People => 2,
            ManagerSubTab::Budgets => 3,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(app.theme.primary_active())
                .fg(app.theme.background()),
        );
    f.render_widget(sub_tabs, chunks[0]);

    // Content based on sub-tab
    match app.manager_sub_tab {
        ManagerSubTab::Accounts => render_accounts_list(f, app, chunks[1]),
        ManagerSubTab::Categories => render_categories_list(f, app, chunks[1]),
        ManagerSubTab::People => render_people_list(f, app, chunks[1]),
        ManagerSubTab::Budgets => render_budgets_list(f, app, chunks[1]),
    }
}

fn render_accounts_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Type", "Active"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(app.theme.syntax_number())));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(app.theme.secondary_active())
            .fg(app.theme.foreground()),
    );

    let rows = app.accounts.iter().map(|acc| {
        let cells = vec![
            Cell::from(acc.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(acc.name.clone()),
            Cell::from(acc.type_.clone()),
            Cell::from(if acc.active { "Yes" } else { "No" }),
        ];
        Row::new(cells).style(Style::default().fg(app.theme.foreground()))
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
    .block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title("Accounts")
            .style(Style::default().fg(app.theme.foreground())),
    );

    f.render_widget(t, area);
}

fn render_categories_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Parent ID"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(app.theme.syntax_number())));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(app.theme.secondary_active())
            .fg(app.theme.foreground()),
    );

    let rows = app.categories.iter().map(|cat| {
        let cells = vec![
            Cell::from(cat.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(cat.name.clone()),
            Cell::from(cat.parent_id.map(|i| i.to_string()).unwrap_or_default()),
        ];
        Row::new(cells).style(Style::default().fg(app.theme.foreground()))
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
    .block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title("Categories")
            .style(Style::default().fg(app.theme.foreground())),
    );

    f.render_widget(t, area);
}

fn render_people_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(app.theme.syntax_number())));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(app.theme.secondary_active())
            .fg(app.theme.foreground()),
    );

    let rows = app.people.iter().map(|person| {
        let cells = vec![
            Cell::from(person.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(person.name.clone()),
        ];
        Row::new(cells).style(Style::default().fg(app.theme.foreground()))
    });

    let t = Table::new(rows, [Constraint::Length(5), Constraint::Min(20)])
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("People")
                .style(Style::default().fg(app.theme.foreground())),
        );

    f.render_widget(t, area);
}

fn render_budgets_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Category ID", "Amount", "Period"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(app.theme.syntax_number())));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(app.theme.secondary_active())
            .fg(app.theme.foreground()),
    );

    let rows = app.budgets.iter().map(|b| {
        let amount_str = format!("{:.2}", b.amount as f64 / 100.0);
        let cells = vec![
            Cell::from(b.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(b.name.clone()),
            Cell::from(b.category_id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(amount_str),
            Cell::from(b.period.clone()),
        ];
        Row::new(cells).style(Style::default().fg(app.theme.foreground()))
    });

    let t = Table::new(
        rows,
        [
            Constraint::Length(5),
            Constraint::Min(15),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Length(10),
        ],
    )
    .header(header)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title("Budgets")
            .style(Style::default().fg(app.theme.foreground())),
    );

    f.render_widget(t, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let hints = match app.current_tab {
        CurrentTab::Home => "Tab: Switch View | n: New Record | t: Theme | ←/→: Month | q: Quit",
        CurrentTab::Manager => {
            "Tab: Switch View | Shift+Tab: Sub-Tab | a: Add | t: Theme | q: Quit"
        }
        CurrentTab::Insights => "Tab: Switch View | t: Theme | ←/→: Month | q: Quit",
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(Style::default().fg(app.theme.foreground()));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let footer_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Min(0),     // Hints
            Constraint::Length(30), // Theme Name
        ])
        .split(inner_area);

    let hints_p = Paragraph::new(Line::from(Span::raw(hints)))
        .style(Style::default().fg(app.theme.muted_foreground()));

    let theme_p = Paragraph::new(Line::from(vec![
        Span::styled("Theme: ", Style::default().fg(app.theme.muted_foreground())),
        Span::styled(&app.theme.name, Style::default().fg(app.theme.accent())),
    ]))
    .alignment(Alignment::Right);

    f.render_widget(hints_p, footer_chunks[0]);
    f.render_widget(theme_p, footer_chunks[1]);
}

// Insights View
fn render_insights(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Sub-tabs
    let sub_titles: Vec<Line> = ["Spending", "Trends", "Budgets"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(app.theme.info()))))
        .collect();

    let sub_tabs = Tabs::new(sub_titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .padding(Padding::horizontal(1))
                .title("Insights")
                .style(Style::default().fg(app.theme.border())),
        )
        .select(match app.insights_sub_tab {
            InsightsSubTab::Spending => 0,
            InsightsSubTab::Trends => 1,
            InsightsSubTab::Budgets => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(app.theme.primary_active())
                .fg(app.theme.background()),
        );
    f.render_widget(sub_tabs, chunks[0]);

    // Render content based on selected sub-tab
    match app.insights_sub_tab {
        InsightsSubTab::Spending => render_insights_spending(f, app, chunks[1]),
        InsightsSubTab::Trends => render_insights_trends(f, app, chunks[1]),
        InsightsSubTab::Budgets => render_insights_budgets(f, app, chunks[1]),
    }
}

fn render_insights_spending(f: &mut Frame, app: &App, area: Rect) {
    // Use cached spending_data if available, otherwise fall back to calculation
    let spending_data = match app.spending_data.is_empty() {
        false => app.spending_data.clone(),
        true => {
            // Fallback: calculate from recent_records
            let mut category_spending: HashMap<String, i64> = HashMap::new();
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

            // Convert to CategorySpending format
            category_spending
                .into_iter()
                .map(|(name, amount)| crate::models::CategorySpending {
                    category_id: None,
                    category_name: Some(name),
                    total_amount: amount,
                })
                .collect()
        }
    };

    // Sort by amount descending
    let mut sorted_data = spending_data.clone();
    sorted_data.sort_by(|a, b| b.total_amount.cmp(&a.total_amount));

    // Find max for scaling
    let max_amount = sorted_data
        .iter()
        .map(|s| s.total_amount)
        .max()
        .unwrap_or(1);
    let total_amount: i64 = sorted_data.iter().map(|s| s.total_amount).sum();

    // Render bar chart
    let bar_width = (area.width as usize).saturating_sub(35);
    let bar_lines: Vec<Line> = sorted_data
        .iter()
        .take(10)
        .map(|spending| {
            let bar_len = match max_amount > 0 {
                true => (spending.total_amount as usize * bar_width) / max_amount as usize,
                false => 0,
            };
            let bar = "█".repeat(bar_len);
            let pct = match total_amount > 0 {
                true => (spending.total_amount as f64 / total_amount as f64) * 100.0,
                false => 0.0,
            };
            let cat_name = spending
                .category_name
                .clone()
                .unwrap_or_else(|| "Uncategorized".to_string());

            Line::from(vec![
                Span::styled(
                    format!("{:<15}", cat_name.chars().take(15).collect::<String>()),
                    Style::default().fg(app.theme.info()),
                ),
                Span::styled(bar, Style::default().fg(app.theme.success())),
                Span::styled(
                    format!(
                        " ${:>7.2} ({:>5.1}%)",
                        spending.total_amount as f64 / 100.0,
                        pct
                    ),
                    Style::default().fg(app.theme.foreground()),
                ),
            ])
        })
        .collect();

    let chart_text = match bar_lines.is_empty() {
        true => Paragraph::new("No spending data. Add records or refresh to see insights.")
            .style(Style::default().fg(app.theme.muted_foreground())),
        false => Paragraph::new(bar_lines),
    };

    let chart = chart_text.block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title(format!("Spending - {}", app.selected_month))
            .style(Style::default().fg(app.theme.foreground())),
    );
    f.render_widget(chart, area);
}

fn render_insights_trends(f: &mut Frame, app: &App, area: Rect) {
    if app.trend_data.is_empty() {
        let paragraph = Paragraph::new("No trend data available. Use 'r' to refresh.")
            .style(Style::default().fg(app.theme.muted_foreground()))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .padding(Padding::horizontal(1))
                    .title("Monthly Trends")
                    .style(Style::default().fg(app.theme.border())),
            );
        f.render_widget(paragraph, area);
        return;
    }

    // Calculate statistics
    let total_spending: i64 = app.trend_data.iter().map(|t| t.total_spending).sum();
    let avg_spending = match app.trend_data.is_empty() {
        false => total_spending / app.trend_data.len() as i64,
        true => 0,
    };
    let max_spending = app
        .trend_data
        .iter()
        .map(|t| t.total_spending)
        .max()
        .unwrap_or(1);

    // Find trend direction (comparing last vs first)
    let trend_direction = match app.trend_data.len() {
        0 | 1 => "→ N/A",
        _ => {
            let first = app.trend_data.first().unwrap().total_spending;
            let last = app.trend_data.last().unwrap().total_spending;
            match last.cmp(&first) {
                std::cmp::Ordering::Greater => "↑ Increasing",
                std::cmp::Ordering::Less => "↓ Decreasing",
                std::cmp::Ordering::Equal => "→ Stable",
            }
        }
    };

    // Build trend lines
    let bar_width = (area.width as usize).saturating_sub(35);
    let trend_lines: Vec<Line> = app
        .trend_data
        .iter()
        .map(|trend| {
            let bar_len = match max_spending > 0 {
                true => (trend.total_spending as usize * bar_width) / max_spending as usize,
                false => 0,
            };
            let bar = "█".repeat(bar_len);

            Line::from(vec![
                Span::styled(
                    format!("{:<12}", trend.period),
                    Style::default().fg(app.theme.info()),
                ),
                Span::styled(bar, Style::default().fg(app.theme.success())),
                Span::styled(
                    format!(
                        " ${:>7.2} ({} txns)",
                        trend.total_spending as f64 / 100.0,
                        trend.transaction_count
                    ),
                    Style::default().fg(app.theme.foreground()),
                ),
            ])
        })
        .collect();

    // Build header with statistics
    let stats_header = vec![
        Line::from(vec![
            Span::styled(
                "Period",
                Style::default()
                    .fg(app.theme.info())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("                 Trend"),
            Span::raw("                          Amount"),
        ]),
        Line::from(vec![Span::styled(
            "─".repeat((area.width as usize).saturating_sub(1)),
            Style::default().fg(app.theme.border()),
        )]),
    ];

    let mut all_lines = stats_header;
    all_lines.extend(trend_lines);

    // Add footer stats
    all_lines.push(Line::from(vec![Span::styled(
        "─".repeat((area.width as usize).saturating_sub(1)),
        Style::default().fg(app.theme.border()),
    )]));
    all_lines.push(Line::from(vec![
        Span::styled("Total: ", Style::default().fg(app.theme.foreground())),
        Span::styled(
            format!("${:.2}", total_spending as f64 / 100.0),
            Style::default().fg(app.theme.success()),
        ),
        Span::raw("  |  "),
        Span::styled("Avg: ", Style::default().fg(app.theme.foreground())),
        Span::styled(
            format!("${:.2}", avg_spending as f64 / 100.0),
            Style::default().fg(app.theme.info()),
        ),
        Span::raw("  |  "),
        Span::styled("Trend: ", Style::default().fg(app.theme.foreground())),
        Span::styled(
            trend_direction,
            Style::default().fg(if trend_direction.starts_with("↑") {
                app.theme.success()
            } else if trend_direction.starts_with("↓") {
                app.theme.warning()
            } else {
                app.theme.info()
            }),
        ),
    ]));

    let chart = Paragraph::new(all_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title("Monthly Trends - Use 'r' to refresh")
            .style(Style::default().fg(app.theme.foreground())),
    );
    f.render_widget(chart, area);
}

fn render_insights_budgets(f: &mut Frame, app: &App, area: Rect) {
    if app.budget_comparisons.is_empty() {
        let paragraph = Paragraph::new("No budget data available. Add budgets to see progress.")
            .style(Style::default().fg(app.theme.muted_foreground()))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .padding(Padding::horizontal(1))
                    .title("Budget Progress")
                    .style(Style::default().fg(app.theme.border())),
            );
        f.render_widget(paragraph, area);
        return;
    }

    // Build budget lines with progress bars
    // Inner width = area.width - 2 (borders) - 2 (padding)
    let inner_width = (area.width as usize).saturating_sub(4);
    // Data columns: Name (30) + Space (1) + % (6) + Space (1) + Status (9) + Space (1) + Amount (18) = 66
    let bar_width = inner_width.saturating_sub(66).max(10);
    // Deduplicate budget comparisons in the view (for identical definitions)
    let mut unique_budgets: Vec<&crate::models::BudgetComparison> = Vec::new();
    for budget in &app.budget_comparisons {
        if !unique_budgets.iter().any(|b| {
            b.budget_name == budget.budget_name
                && b.category_name == budget.category_name
                && b.budget_limit == budget.budget_limit
                && b.period == budget.period
        }) {
            unique_budgets.push(budget);
        }
    }

    let budget_lines: Vec<Line> = unique_budgets
        .into_iter()
        .map(|budget| {
            // Calculate percentage
            let percentage = match budget.budget_limit > 0 {
                true => (budget.actual_spending as f64 / budget.budget_limit as f64) * 100.0,
                false => 0.0,
            };

            // Determine bar color and status
            let (bar_color, status_symbol) = match () {
                _ if budget.actual_spending > budget.budget_limit => {
                    (app.theme.warning(), "⚠️ OVER")
                } // Over budget (red/orange)
                _ if percentage > 80.0 => (app.theme.info(), "⚡ Caution"), // Caution zone (cyan)
                _ => (app.theme.success(), "✓ Good"),                       // Under control (green)
            };

            // Build progress bar
            let bar_len = match budget.budget_limit > 0 {
                true => ((budget.actual_spending as usize * bar_width)
                    / budget.budget_limit as usize)
                    .min(bar_width), // Cap at bar_width
                false => 0,
            };
            let bar = "█".repeat(bar_len);
            let empty = "░".repeat(bar_width.saturating_sub(bar_len));

            // Period indicator
            let period_indicator = match budget.period.to_lowercase().as_str() {
                "monthly" => "🔄 ",
                "yearly" => "📅 ",
                "weekly" => "📅 ",
                _ => "",
            };

            // Budget name (with category if available)
            let budget_label = match budget.category_name.as_ref() {
                Some(cat) if cat == "Uncategorized" => {
                    format!("{}{}", period_indicator, budget.budget_name)
                }
                Some(cat) => format!("{}{}({})", period_indicator, budget.budget_name, cat),
                None => format!("{}{}", period_indicator, budget.budget_name),
            };

            Line::from(vec![
                // Budget name
                Span::styled(
                    format!(
                        "{:<30}",
                        if budget_label.len() > 30 {
                            format!("{}...", &budget_label[..27])
                        } else {
                            budget_label
                        }
                    ),
                    Style::default().fg(app.theme.info()),
                ),
                // Progress bar
                Span::styled(bar, Style::default().fg(bar_color)),
                Span::styled(empty, Style::default().fg(app.theme.border())),
                // Status and percentage
                Span::raw(" "),
                Span::styled(
                    format!("{:>6.1}%", percentage),
                    Style::default().fg(bar_color),
                ),
                Span::raw(" "),
                Span::styled(
                    format!("{:>9}", status_symbol),
                    Style::default().fg(bar_color),
                ),
                // Amount info
                Span::styled(
                    format!(
                        " ${:>7.2}/${:>7.2}",
                        budget.actual_spending as f64 / 100.0,
                        budget.budget_limit as f64 / 100.0
                    ),
                    Style::default().fg(app.theme.foreground()),
                ),
            ])
        })
        .collect();

    // Add header
    let header = vec![
        Line::from(vec![
            Span::styled(
                format!("{:<30}", "Budget"),
                Style::default()
                    .fg(app.theme.info())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:<width$}", "Progress", width = bar_width + 8),
                Style::default()
                    .fg(app.theme.foreground())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{:<10}", "Status"),
                Style::default()
                    .fg(app.theme.foreground())
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Amount",
                Style::default()
                    .fg(app.theme.foreground())
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![Span::styled(
            "─".repeat((area.width as usize).saturating_sub(1)),
            Style::default().fg(app.theme.border()),
        )]),
    ];

    let mut all_lines = header;
    all_lines.extend(budget_lines);

    // Calculate summary statistics
    let total_budget: i64 = app.budget_comparisons.iter().map(|b| b.budget_limit).sum();
    let total_spent: i64 = app
        .budget_comparisons
        .iter()
        .map(|b| b.actual_spending)
        .sum();
    let over_budget_count = app
        .budget_comparisons
        .iter()
        .filter(|b| b.actual_spending > b.budget_limit)
        .count();

    // Add footer
    all_lines.push(Line::from(vec![Span::styled(
        "─".repeat(inner_width),
        Style::default().fg(app.theme.border()),
    )]));

    match over_budget_count > 0 {
        true => all_lines.push(Line::from(vec![
            Span::styled("⚠️  ", Style::default().fg(app.theme.warning())),
            Span::styled(
                format!("{} budget(s) over limit", over_budget_count),
                Style::default().fg(app.theme.warning()),
            ),
            Span::raw(" | "),
            Span::styled("Total: ", Style::default().fg(app.theme.foreground())),
            Span::styled(
                format!(
                    "${:.2}/${:.2}",
                    total_spent as f64 / 100.0,
                    total_budget as f64 / 100.0
                ),
                Style::default().fg(app.theme.warning()),
            ),
        ])),
        false => all_lines.push(Line::from(vec![
            Span::styled("✓ ", Style::default().fg(app.theme.success())),
            Span::styled(
                "All budgets on track",
                Style::default().fg(app.theme.success()),
            ),
            Span::raw(" | "),
            Span::styled("Total: ", Style::default().fg(app.theme.foreground())),
            Span::styled(
                format!(
                    "${:.2}/${:.2}",
                    total_spent as f64 / 100.0,
                    total_budget as f64 / 100.0
                ),
                Style::default().fg(app.theme.success()),
            ),
        ])),
    }

    let chart = Paragraph::new(all_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .padding(Padding::horizontal(1))
            .title(format!(
                "Budget Progress ({}) - ←/→: Switch Month",
                app.selected_month
            ))
            .style(Style::default().fg(app.theme.foreground())),
    );
    f.render_widget(chart, area);
}

// ============================================================================
// Import Modal Rendering
// ============================================================================

fn render_import_modal(f: &mut Frame, app: &App) {
    if app.import_state.is_none() {
        return;
    }

    match app.import_modal_step {
        crate::models::ImportModalStep::SelectFile => render_file_selection_modal(f, app),
        crate::models::ImportModalStep::Preview => render_import_preview_modal(f, app),
        crate::models::ImportModalStep::Importing => render_import_progress_modal(f, app),
        crate::models::ImportModalStep::Result => render_import_result_modal(f, app),
    }
}

fn render_file_selection_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 35, f.area());
    f.render_widget(Clear, area);

    let state = app.import_state.as_ref().unwrap();
    let title = format!(
        "Import Data (Format: {})",
        match state.format {
            crate::models::ImportFormat::Csv => "CSV",
            crate::models::ImportFormat::Json => "JSON",
        }
    );

    let block = Block::default().title(title).borders(Borders::ALL).style(
        Style::default()
            .bg(app.theme.background())
            .fg(app.theme.border()),
    );

    let mut lines = vec![];

    match state.file_path.is_empty() {
        false => lines.push(Line::from(vec![
            Span::styled("File: ", Style::default().fg(app.theme.info())),
            Span::raw(state.file_path.clone()),
        ])),
        true => lines.push(Line::from(vec![
            Span::styled("File: ", Style::default().fg(app.theme.info())),
            Span::styled(
                "(enter file path)",
                Style::default()
                    .fg(app.theme.foreground())
                    .add_modifier(Modifier::ITALIC),
            ),
        ])),
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Input path: ", Style::default().fg(app.theme.foreground())),
        Span::raw(app.input_buffer.clone()),
    ]));

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("↵ Continue", Style::default().fg(app.theme.success())),
        Span::raw(" | "),
        Span::styled("Esc Cancel", Style::default().fg(app.theme.error())),
    ]));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn render_import_preview_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(65, 50, f.area());
    f.render_widget(Clear, area);

    let state = app.import_state.as_ref().unwrap();

    let block = Block::default()
        .title("Import Preview")
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(
            Style::default()
                .bg(app.theme.background())
                .fg(app.theme.border()),
        );

    let mut lines = vec![];

    lines.push(Line::from(vec![
        Span::styled("File: ", Style::default().fg(app.theme.info())),
        Span::raw(state.file_path.clone()),
    ]));

    lines.push(Line::from(vec![
        Span::styled("Format: ", Style::default().fg(app.theme.info())),
        Span::raw(match state.format {
            crate::models::ImportFormat::Csv => "CSV",
            crate::models::ImportFormat::Json => "JSON",
        }),
    ]));

    lines.push(Line::from(""));

    let total_records = state.records_to_import.len();
    let duplicate_count = state.duplicate_count();
    let non_dup_count = state.non_duplicate_count();

    lines.push(Line::from(vec![
        Span::styled(
            "Total Records: ",
            Style::default().fg(app.theme.foreground()),
        ),
        Span::raw(format!("{}", total_records)),
    ]));

    lines.push(Line::from(vec![
        Span::styled(
            "Duplicate Records: ",
            Style::default().fg(app.theme.warning()),
        ),
        Span::raw(format!("{}", duplicate_count)),
    ]));

    lines.push(Line::from(vec![
        Span::styled(
            "Records to Import: ",
            Style::default().fg(app.theme.success()),
        ),
        Span::raw(format!("{}", non_dup_count)),
    ]));

    lines.push(Line::from(""));

    let skip_status = match state.skip_duplicates {
        true => "ON",
        false => "OFF",
    };
    let skip_color = match state.skip_duplicates {
        true => app.theme.success(),
        false => app.theme.warning(),
    };

    lines.push(Line::from(vec![
        Span::styled(
            "Skip Duplicates: ",
            Style::default().fg(app.theme.foreground()),
        ),
        Span::styled(
            skip_status,
            Style::default().fg(skip_color).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" (Tab to toggle)"),
    ]));

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("↵ Import", Style::default().fg(app.theme.success())),
        Span::raw(" | "),
        Span::styled("Esc Cancel", Style::default().fg(app.theme.error())),
    ]));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn render_import_progress_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 30, f.area());
    f.render_widget(Clear, area);

    let state = app.import_state.as_ref().unwrap();

    let block = Block::default()
        .title("Importing...")
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(
            Style::default()
                .bg(app.theme.background())
                .fg(app.theme.border()),
        );

    let mut lines = vec![];

    lines.push(Line::from(vec![
        Span::styled("Progress: ", Style::default().fg(app.theme.foreground())),
        Span::raw(format!(
            "{}/{}",
            state.import_progress,
            state.records_to_import.len()
        )),
    ]));

    let total = state.records_to_import.len().max(1);
    let percentage = (state.import_progress * 100) / total;

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("█", Style::default().fg(app.theme.accent())),
        Span::raw(" "),
        Span::raw(format!("{}%", percentage)),
    ]));

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "Processing...",
        Style::default()
            .fg(app.theme.info())
            .add_modifier(Modifier::ITALIC),
    )]));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

fn render_import_result_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(65, 50, f.area());
    f.render_widget(Clear, area);

    let state = app.import_state.as_ref().unwrap();
    let result = state.last_import_result.as_ref();

    let border_color = match result {
        Some(r) if r.errors.is_empty() => app.theme.success(),
        _ => app.theme.error(),
    };

    let block = Block::default()
        .title("Import Results")
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .style(Style::default().bg(app.theme.background()).fg(border_color));

    let mut lines = vec![];

    if let Some(result) = result {
        let status_icon = match result.errors.is_empty() {
            true => "✓",
            false => "✗",
        };
        let status_color = match result.errors.is_empty() {
            true => app.theme.success(),
            false => app.theme.error(),
        };

        lines.push(Line::from(vec![
            Span::styled(status_icon, Style::default().fg(status_color)),
            Span::raw(" "),
            Span::styled(
                if result.errors.is_empty() {
                    "Import Successful"
                } else {
                    "Import Completed with Errors"
                },
                Style::default().fg(status_color),
            ),
        ]));

        lines.push(Line::from(""));

        lines.push(Line::from(vec![
            Span::styled("Imported: ", Style::default().fg(app.theme.success())),
            Span::raw(format!("{}", result.imported_count)),
        ]));

        if result.skipped_count > 0 {
            lines.push(Line::from(vec![
                Span::styled("Skipped: ", Style::default().fg(app.theme.warning())),
                Span::raw(format!("{}", result.skipped_count)),
            ]));
        }

        if !result.errors.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::styled(
                "Errors:",
                Style::default()
                    .fg(app.theme.error())
                    .add_modifier(Modifier::BOLD),
            )]));

            for error in result.errors.iter().take(5) {
                lines.push(Line::from(vec![
                    Span::raw(format!("  Row {}: ", error.row)),
                    Span::styled(error.reason.clone(), Style::default().fg(app.theme.error())),
                ]));
            }

            if result.errors.len() > 5 {
                lines.push(Line::from(vec![Span::raw(format!(
                    "  ... and {} more errors",
                    result.errors.len() - 5
                ))]));
            }
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("↵ Close", Style::default().fg(app.theme.info())),
        Span::raw(" | "),
        Span::styled("Esc", Style::default().fg(app.theme.info())),
    ]));

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);
}

use crate::app::{ActiveModal, App, CurrentTab, InsightsSubTab, ManagerSubTab};
use crate::theme;
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, Tabs},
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
}

fn render_add_entity_modal(f: &mut Frame, app: &App, title: &str, hint: &str) {
    let area = centered_rect(60, 40, f.area()); // Increased height for search results
    f.render_widget(Clear, area);

    // Use red border for error state, otherwise use theme border
    let border_color = if app.has_validation_error() {
        theme::ERROR
    } else {
        theme::BORDER
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .style(Style::default().bg(theme::BACKGROUND).fg(border_color));

    let mut lines = vec![];

    // Show validation error first if present
    if let Some(error_msg) = &app.validation_error {
        lines.push(Line::from(vec![Span::styled(
            format!("✗ Error: {}", error_msg),
            Style::default()
                .fg(theme::ERROR)
                .add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(vec![
        Span::styled("Format: ", Style::default().fg(theme::INFO)),
        Span::raw(hint),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Input: ", Style::default().fg(theme::INFO)),
        Span::raw(app.input_buffer.clone()),
    ]));

    // Add search results if available
    if !app.search_results.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Search Results (↑↓ to select, Enter to confirm):",
            Style::default().fg(theme::SUCCESS),
        )]));

        for (idx, result) in app.search_results.iter().enumerate() {
            let selected = idx == app.search_selected_index;
            let name = match result {
                crate::app::SearchResult::Category(cat) => cat.name.clone(),
                crate::app::SearchResult::Account(acc) => acc.name.clone(),
                crate::app::SearchResult::Person(per) => per.name.clone(),
            };

            let line_style = if selected {
                Style::default()
                    .bg(theme::PRIMARY_ACTIVE)
                    .fg(theme::BACKGROUND)
            } else {
                Style::default().fg(theme::FOREGROUND)
            };

            let marker = if selected { "▸ " } else { "  " };
            lines.push(Line::from(vec![Span::styled(
                format!("{}{}", marker, name),
                line_style,
            )]));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "(Enter to submit, Esc to cancel)",
        Style::default().fg(theme::MUTED_FOREGROUND),
    )]));

    let content = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme::FOREGROUND));

    f.render_widget(content, area);
}

fn render_add_record_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 25, f.area());
    f.render_widget(Clear, area); // Clear background

    // Use red border for error state, otherwise use theme border
    let border_color = if app.has_validation_error() {
        theme::ERROR
    } else {
        theme::BORDER
    };

    let block = Block::default()
        .title("Add Record")
        .borders(Borders::ALL)
        .style(Style::default().bg(theme::BACKGROUND).fg(border_color));

    let mut lines = vec![];

    // Show validation error first if present
    if let Some(error_msg) = &app.validation_error {
        lines.push(Line::from(vec![Span::styled(
            format!("✗ Error: {}", error_msg),
            Style::default()
                .fg(theme::ERROR)
                .add_modifier(Modifier::BOLD),
        )]));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(vec![
        Span::styled("Format: ", Style::default().fg(theme::INFO)),
        Span::raw("YYYY-MM-DD;Amount;Note(optional)"),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled("Input: ", Style::default().fg(theme::INFO)),
        Span::raw(app.input_buffer.clone()),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        "(Enter to submit, Esc to cancel)",
        Style::default().fg(theme::MUTED_FOREGROUND),
    )]));

    let content = Paragraph::new(lines)
        .block(block)
        .style(Style::default().fg(theme::FOREGROUND));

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
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(theme::ACCENT))))
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Bagels")
                .style(Style::default().fg(theme::BORDER)),
        )
        .select(match app.current_tab {
            CurrentTab::Home => 0,
            CurrentTab::Manager => 1,
            CurrentTab::Insights => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(theme::PRIMARY_ACTIVE)
                .fg(theme::BACKGROUND),
        );

    f.render_widget(tabs, area);
}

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
                .title("Accounts Summary")
                .style(Style::default().fg(theme::BORDER)),
        )
        .style(Style::default().fg(theme::INFO));
    f.render_widget(summary, chunks[0]);

    // Records Table
    let header_cells = ["Date", "Payee", "Note", "Amount"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme::WARNING)));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(theme::SECONDARY_ACTIVE)
            .fg(theme::FOREGROUND),
    );

    let rows = app.recent_records.iter().map(|(record, splits)| {
        let total = splits.iter().map(|s| s.amount).sum::<i64>();
        let amount_str = format!("{:.2}", total as f64 / 100.0);
        let cells = vec![
            Cell::from(record.date.clone()),
            Cell::from(record.payee_id.map(|id| id.to_string()).unwrap_or_default()),
            Cell::from(record.note.clone().unwrap_or_default()),
            Cell::from(amount_str),
        ];
        Row::new(cells).style(Style::default().fg(theme::FOREGROUND))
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
            .title("Recent Records")
            .style(Style::default().fg(theme::BORDER)),
    );

    f.render_widget(t, chunks[1]);
}

fn render_manager(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Sub-tabs (include Budgets)
    let sub_titles: Vec<Line> = ["Accounts", "Categories", "People", "Budgets"]
        .iter()
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(theme::INFO))))
        .collect();

    let sub_tabs = Tabs::new(sub_titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Manager")
                .style(Style::default().fg(theme::BORDER)),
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
                .bg(theme::PRIMARY_ACTIVE)
                .fg(theme::BACKGROUND),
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
        .map(|h| Cell::from(*h).style(Style::default().fg(theme::SYNTAX_NUMBER)));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(theme::SECONDARY_ACTIVE)
            .fg(theme::FOREGROUND),
    );

    let rows = app.accounts.iter().map(|acc| {
        let cells = vec![
            Cell::from(acc.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(acc.name.clone()),
            Cell::from(acc.type_.clone()),
            Cell::from(if acc.active { "Yes" } else { "No" }),
        ];
        Row::new(cells).style(Style::default().fg(theme::FOREGROUND))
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
            .title("Accounts")
            .style(Style::default().fg(theme::BORDER)),
    );

    f.render_widget(t, area);
}

fn render_categories_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Parent ID"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme::SYNTAX_NUMBER)));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(theme::SECONDARY_ACTIVE)
            .fg(theme::FOREGROUND),
    );

    let rows = app.categories.iter().map(|cat| {
        let cells = vec![
            Cell::from(cat.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(cat.name.clone()),
            Cell::from(cat.parent_id.map(|i| i.to_string()).unwrap_or_default()),
        ];
        Row::new(cells).style(Style::default().fg(theme::FOREGROUND))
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
            .title("Categories")
            .style(Style::default().fg(theme::BORDER)),
    );

    f.render_widget(t, area);
}

fn render_people_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme::SYNTAX_NUMBER)));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(theme::SECONDARY_ACTIVE)
            .fg(theme::FOREGROUND),
    );

    let rows = app.people.iter().map(|person| {
        let cells = vec![
            Cell::from(person.id.map(|i| i.to_string()).unwrap_or_default()),
            Cell::from(person.name.clone()),
        ];
        Row::new(cells).style(Style::default().fg(theme::FOREGROUND))
    });

    let t = Table::new(rows, [Constraint::Length(5), Constraint::Min(20)])
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("People")
                .style(Style::default().fg(theme::BORDER)),
        );

    f.render_widget(t, area);
}

fn render_budgets_list(f: &mut Frame, app: &App, area: Rect) {
    let header_cells = ["ID", "Name", "Category ID", "Amount", "Period"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(theme::SYNTAX_NUMBER)));
    let header = Row::new(header_cells).style(
        Style::default()
            .bg(theme::SECONDARY_ACTIVE)
            .fg(theme::FOREGROUND),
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
        Row::new(cells).style(Style::default().fg(theme::FOREGROUND))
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
            .title("Budgets")
            .style(Style::default().fg(theme::BORDER)),
    );

    f.render_widget(t, area);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let hints = match app.current_tab {
        CurrentTab::Home => "Tab: Switch View | n: New Record | q: Quit",
        CurrentTab::Manager => "Tab: Switch View | Shift+Tab: Sub-Tab | a: Add | q: Quit",
        CurrentTab::Insights => "Tab: Switch View | q: Quit",
    };
    let p = Paragraph::new(hints)
        .style(Style::default().fg(theme::MUTED_FOREGROUND))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().fg(theme::BORDER)),
        );
    f.render_widget(p, area);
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
        .map(|t| Line::from(Span::styled(*t, Style::default().fg(theme::INFO))))
        .collect();

    let sub_tabs = Tabs::new(sub_titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Insights")
                .style(Style::default().fg(theme::BORDER)),
        )
        .select(match app.insights_sub_tab {
            InsightsSubTab::Spending => 0,
            InsightsSubTab::Trends => 1,
            InsightsSubTab::Budgets => 2,
        })
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(theme::PRIMARY_ACTIVE)
                .fg(theme::BACKGROUND),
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
    let spending_data = if !app.spending_data.is_empty() {
        app.spending_data.clone()
    } else {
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
            let bar_len = if max_amount > 0 {
                (spending.total_amount as usize * bar_width) / max_amount as usize
            } else {
                0
            };
            let bar = "█".repeat(bar_len);
            let pct = if total_amount > 0 {
                (spending.total_amount as f64 / total_amount as f64) * 100.0
            } else {
                0.0
            };
            let cat_name = spending
                .category_name
                .clone()
                .unwrap_or_else(|| "Uncategorized".to_string());

            Line::from(vec![
                Span::styled(
                    format!("{:<15}", cat_name.chars().take(15).collect::<String>()),
                    Style::default().fg(theme::INFO),
                ),
                Span::styled(bar, Style::default().fg(theme::SUCCESS)),
                Span::styled(
                    format!(
                        " ${:>7.2} ({:>5.1}%)",
                        spending.total_amount as f64 / 100.0,
                        pct
                    ),
                    Style::default().fg(theme::FOREGROUND),
                ),
            ])
        })
        .collect();

    let chart_text = if bar_lines.is_empty() {
        Paragraph::new("No spending data. Add records or refresh to see insights.")
            .style(Style::default().fg(theme::MUTED_FOREGROUND))
    } else {
        Paragraph::new(bar_lines)
    };

    let chart = chart_text.block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!("Spending - {}", app.selected_month))
            .style(Style::default().fg(theme::BORDER)),
    );
    f.render_widget(chart, area);
}

fn render_insights_trends(f: &mut Frame, app: &App, area: Rect) {
    if app.trend_data.is_empty() {
        let paragraph = Paragraph::new("No trend data available. Use 'r' to refresh.")
            .style(Style::default().fg(theme::MUTED_FOREGROUND))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Monthly Trends")
                    .style(Style::default().fg(theme::BORDER)),
            );
        f.render_widget(paragraph, area);
        return;
    }

    // Calculate statistics
    let total_spending: i64 = app.trend_data.iter().map(|t| t.total_spending).sum();
    let avg_spending = if !app.trend_data.is_empty() {
        total_spending / app.trend_data.len() as i64
    } else {
        0
    };
    let max_spending = app
        .trend_data
        .iter()
        .map(|t| t.total_spending)
        .max()
        .unwrap_or(1);

    // Find trend direction (comparing last vs first)
    let trend_direction = if app.trend_data.len() >= 2 {
        let first = app.trend_data.first().unwrap().total_spending;
        let last = app.trend_data.last().unwrap().total_spending;
        if last > first {
            "↑ Increasing"
        } else if last < first {
            "↓ Decreasing"
        } else {
            "→ Stable"
        }
    } else {
        "→ N/A"
    };

    // Build trend lines
    let bar_width = (area.width as usize).saturating_sub(35);
    let trend_lines: Vec<Line> = app
        .trend_data
        .iter()
        .map(|trend| {
            let bar_len = if max_spending > 0 {
                (trend.total_spending as usize * bar_width) / max_spending as usize
            } else {
                0
            };
            let bar = "█".repeat(bar_len);

            Line::from(vec![
                Span::styled(
                    format!("{:<12}", trend.period),
                    Style::default().fg(theme::INFO),
                ),
                Span::styled(bar, Style::default().fg(theme::SUCCESS)),
                Span::styled(
                    format!(
                        " ${:>7.2} ({} txns)",
                        trend.total_spending as f64 / 100.0,
                        trend.transaction_count
                    ),
                    Style::default().fg(theme::FOREGROUND),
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
                    .fg(theme::INFO)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("                 Trend"),
            Span::raw("                          Amount"),
        ]),
        Line::from(vec![Span::styled(
            "─".repeat((area.width as usize).saturating_sub(1)),
            Style::default().fg(theme::BORDER),
        )]),
    ];

    let mut all_lines = stats_header;
    all_lines.extend(trend_lines);

    // Add footer stats
    all_lines.push(Line::from(vec![Span::styled(
        "─".repeat((area.width as usize).saturating_sub(1)),
        Style::default().fg(theme::BORDER),
    )]));
    all_lines.push(Line::from(vec![
        Span::styled("Total: ", Style::default().fg(theme::FOREGROUND)),
        Span::styled(
            format!("${:.2}", total_spending as f64 / 100.0),
            Style::default().fg(theme::SUCCESS),
        ),
        Span::raw("  |  "),
        Span::styled("Avg: ", Style::default().fg(theme::FOREGROUND)),
        Span::styled(
            format!("${:.2}", avg_spending as f64 / 100.0),
            Style::default().fg(theme::INFO),
        ),
        Span::raw("  |  "),
        Span::styled("Trend: ", Style::default().fg(theme::FOREGROUND)),
        Span::styled(
            trend_direction,
            Style::default().fg(if trend_direction.starts_with("↑") {
                theme::SUCCESS
            } else if trend_direction.starts_with("↓") {
                theme::WARNING
            } else {
                theme::INFO
            }),
        ),
    ]));

    let chart = Paragraph::new(all_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Monthly Trends - Use 'r' to refresh")
            .style(Style::default().fg(theme::BORDER)),
    );
    f.render_widget(chart, area);
}

fn render_insights_budgets(f: &mut Frame, app: &App, area: Rect) {
    if app.budget_comparisons.is_empty() {
        let paragraph = Paragraph::new("No budget data available. Add budgets to see progress.")
            .style(Style::default().fg(theme::MUTED_FOREGROUND))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Budget Progress")
                    .style(Style::default().fg(theme::BORDER)),
            );
        f.render_widget(paragraph, area);
        return;
    }

    // Build budget lines with progress bars
    let bar_width = (area.width as usize).saturating_sub(50);
    let budget_lines: Vec<Line> = app
        .budget_comparisons
        .iter()
        .map(|budget| {
            // Calculate percentage
            let percentage = if budget.budget_limit > 0 {
                (budget.actual_spending as f64 / budget.budget_limit as f64) * 100.0
            } else {
                0.0
            };

            // Determine bar color and status
            let (bar_color, status_symbol) = if budget.actual_spending > budget.budget_limit {
                (theme::WARNING, "⚠️ OVER") // Over budget (red/orange)
            } else if percentage > 80.0 {
                (theme::INFO, "⚡ Caution") // Caution zone (cyan)
            } else {
                (theme::SUCCESS, "✓ Good") // Under control (green)
            };

            // Build progress bar
            let bar_len = if budget.budget_limit > 0 {
                ((budget.actual_spending as usize * bar_width) / budget.budget_limit as usize)
                    .min(bar_width) // Cap at bar_width
            } else {
                0
            };
            let bar = "█".repeat(bar_len);
            let empty = "░".repeat(bar_width.saturating_sub(bar_len));

            // Budget name (with category if available)
            let budget_label = if let Some(cat) = &budget.category_name {
                if cat == "Uncategorized" {
                    budget.budget_name.clone()
                } else {
                    format!("{} ({})", budget.budget_name, cat)
                }
            } else {
                budget.budget_name.clone()
            };

            Line::from(vec![
                // Budget name
                Span::styled(
                    format!("{:<20}", budget_label.chars().take(20).collect::<String>()),
                    Style::default().fg(theme::INFO),
                ),
                // Progress bar
                Span::styled(bar, Style::default().fg(bar_color)),
                Span::styled(empty, Style::default().fg(theme::BORDER)),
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
                        " ${:>6.2}/${:>6.2}",
                        budget.actual_spending as f64 / 100.0,
                        budget.budget_limit as f64 / 100.0
                    ),
                    Style::default().fg(theme::FOREGROUND),
                ),
            ])
        })
        .collect();

    // Add header
    let header = vec![
        Line::from(vec![
            Span::styled(
                "Budget",
                Style::default()
                    .fg(theme::INFO)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("              Progress"),
            Span::raw("                    Status      Amount"),
        ]),
        Line::from(vec![Span::styled(
            "─".repeat((area.width as usize).saturating_sub(1)),
            Style::default().fg(theme::BORDER),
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
        "─".repeat((area.width as usize).saturating_sub(1)),
        Style::default().fg(theme::BORDER),
    )]));

    if over_budget_count > 0 {
        all_lines.push(Line::from(vec![
            Span::styled("⚠️  ", Style::default().fg(theme::WARNING)),
            Span::styled(
                format!("{} budget(s) over limit", over_budget_count),
                Style::default().fg(theme::WARNING),
            ),
            Span::raw(" | "),
            Span::styled("Total: ", Style::default().fg(theme::FOREGROUND)),
            Span::styled(
                format!(
                    "${:.2}/${:.2}",
                    total_spent as f64 / 100.0,
                    total_budget as f64 / 100.0
                ),
                Style::default().fg(theme::WARNING),
            ),
        ]));
    } else {
        all_lines.push(Line::from(vec![
            Span::styled("✓ ", Style::default().fg(theme::SUCCESS)),
            Span::styled("All budgets on track", Style::default().fg(theme::SUCCESS)),
            Span::raw(" | "),
            Span::styled("Total: ", Style::default().fg(theme::FOREGROUND)),
            Span::styled(
                format!(
                    "${:.2}/${:.2}",
                    total_spent as f64 / 100.0,
                    total_budget as f64 / 100.0
                ),
                Style::default().fg(theme::SUCCESS),
            ),
        ]));
    }

    let chart = Paragraph::new(all_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Budget Progress - Use 'r' to refresh")
            .style(Style::default().fg(theme::BORDER)),
    );
    f.render_widget(chart, area);
}

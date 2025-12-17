# Phase 3.6: Dashboard Enhancements - Planning Document

## Objective

Enhance the Home tab with a quick-view dashboard displaying key financial metrics and summary information, giving users an at-a-glance view of their financial status.

---

## Current State

**Phase 3.5 Status:** ✅ Complete
- Form validation backend implemented
- UI error display integrated
- All forms now validate before submission
- 42 tests passing (100%)

**Current Home Tab:** Minimal display showing navigation options

---

## Proposed Dashboard Features

### 1. Summary Statistics Block
Display key metrics in a clean, organized section:

```
┌─────────────────────────────────────────┐
│         FINANCIAL SUMMARY (This Month)  │
├─────────────────────────────────────────┤
│  Total Spent:        $1,234.56          │
│  Transaction Count:  42 transactions    │
│  Average Per Transaction: $29.39        │
│  Budget Status:      3 alerts           │
└─────────────────────────────────────────┘
```

**Data Points:**
- Total spending for current month
- Number of transactions this month
- Average transaction amount
- Count of over-budget categories

### 2. Top Categories Widget
Show spending distribution across top 5 categories:

```
┌──────────────────────────────────────┐
│       TOP 5 SPENDING CATEGORIES      │
├──────────────────────────────────────┤
│  1. Groceries      $234.56  [====  ] │
│  2. Utilities      $156.78  [===   ] │
│  3. Entertainment  $145.23  [==    ] │
│  4. Transport      $125.00  [==    ] │
│  5. Dining Out     $89.45   [=     ] │
└──────────────────────────────────────┘
```

**Implementation:**
- Use existing `get_spending_by_category()` method
- Show category name, amount, percentage bar
- Color-code bars (green for normal, yellow for caution, red for over-budget)

### 3. Recent Transactions List
Display last 5 transactions for quick reference:

```
┌─────────────────────────────────────────────┐
│          RECENT TRANSACTIONS                │
├─────────────────────────────────────────────┤
│  2024-12-16  Grocery Store    $45.32  Food │
│  2024-12-15  Gas Station      $55.00  Car  │
│  2024-12-15  Electric Bill   $120.00 Utils │
│  2024-12-14  Coffee Shop      $6.50   Food │
│  2024-12-14  Streaming Sub   $14.99  Ent  │
└─────────────────────────────────────────────┘
```

**Implementation:**
- Use existing `get_recent_records()` method
- Show date, description, amount, category
- Color-code by category type

### 4. Quick Budget Alert
Show budget warnings/alerts for current period:

```
┌──────────────────────────────────────┐
│          BUDGET ALERTS              │
├──────────────────────────────────────┤
│  ⚠️ Dining Out: 85% of monthly      │
│  ✗ Utilities: OVER budget by $12.50 │
│  → Groceries: On track              │
└──────────────────────────────────────┘
```

**Implementation:**
- Use existing `get_budget_comparison()` method
- Show alerts for categories > 75% of budget
- Show warnings for categories over budget
- Use color coding (yellow, red, green)

---

## Implementation Plan

### Phase 1: Dashboard Model & Methods
**Time Estimate:** 1-1.5 hours

Create new data structures and methods in app.rs:

```rust
pub struct DashboardData {
    total_spent: i64,          // cents
    transaction_count: usize,
    average_transaction: i64,  // cents
    budget_alerts: Vec<BudgetAlert>,
    top_categories: Vec<(Category, i64, f32)>,  // category, amount, percentage
    recent_transactions: Vec<Record>,
}

pub struct BudgetAlert {
    pub category_id: i64,
    pub category_name: String,
    pub alert_type: AlertType,
    pub percentage: f32,
    pub amount_used: i64,
    pub amount_limit: i64,
}

pub enum AlertType {
    OnTrack,
    Caution(f32),   // percentage
    Over(i64),      // amount over
}

impl App {
    pub fn load_dashboard_data(&mut self) -> Result<DashboardData, String> {
        // Fetch all required data from database
    }
    
    pub fn get_monthly_summary(&self) -> Result<(i64, usize, i64), String> {
        // Total spent, transaction count, average amount
    }
}
```

**Tests to Write:**
1. `test_dashboard_data_structure` - Verify DashboardData creation
2. `test_get_monthly_summary` - Verify monthly calculations
3. `test_load_dashboard_data` - Verify data fetching
4. `test_budget_alert_creation` - Verify alert generation

### Phase 2: Dashboard Rendering (ui.rs)
**Time Estimate:** 1.5-2 hours

Add dashboard rendering function:

```rust
pub fn render_dashboard(app: &App, area: Rect) -> Table {
    // 1. Render summary block
    // 2. Render top categories
    // 3. Render recent transactions
    // 4. Render budget alerts
}
```

**Components:**
- `render_summary_block()` - Summary statistics section
- `render_top_categories_widget()` - Top 5 categories bar chart
- `render_recent_transactions_widget()` - Recent transactions list
- `render_budget_alerts_widget()` - Budget warning section

**Styling:**
- Use existing theme colors
- Maintain consistent spacing
- Add visual separators between sections
- Use appropriate colors for alerts (green/yellow/red)

**Tests to Write:**
1. `test_dashboard_summary_rendering` - Verify text output
2. `test_top_categories_rendering` - Verify bar chart layout
3. `test_recent_transactions_rendering` - Verify list layout
4. `test_budget_alerts_rendering` - Verify alert display

### Phase 3: Home Tab Integration
**Time Estimate:** 0.5-1 hour

Update home tab rendering in ui.rs:

```rust
pub fn render_home_tab(app: &App, area: Rect) {
    if app.dashboard_data.is_some() {
        render_dashboard(app, area)
    } else {
        render_welcome_screen(app, area)
    }
}
```

**Changes:**
- Replace minimal home tab content with dashboard
- Add data refresh handling
- Handle data load errors gracefully
- Show loading state while fetching

**Tests to Write:**
1. `test_home_tab_shows_dashboard` - Verify dashboard display
2. `test_home_tab_handles_loading` - Verify loading state
3. `test_home_tab_handles_error` - Verify error display

### Phase 4: Testing & Polish
**Time Estimate:** 1-1.5 hours

- Run full test suite
- Format with `task fmt`
- Lint with `task clippy`
- Manual UI testing
- Documentation updates
- Verify all tests pass

---

## Success Criteria

✅ Dashboard displays on Home tab
✅ Summary statistics calculated correctly
✅ Top 5 categories displayed with percentages
✅ Recent transactions shown in table
✅ Budget alerts displayed with proper styling
✅ All data fetches use existing database methods
✅ Error handling for data fetch failures
✅ 15+ new tests added, all passing
✅ Code formatted and linted clean
✅ Total test count ≥ 57 (42 + 15)

---

## Data Dependencies

**Existing Methods Used:**
- `app.db.get_recent_records(limit)` - For recent transactions
- `app.db.get_spending_by_category(start, end)` - For top categories
- `app.db.get_budget_comparison()` - For budget alerts
- `app.db.get_records_by_date(start, end, limit)` - For monthly calculations

**New Methods Needed:**
- `App::get_monthly_summary()` - Calculate total/count/average for current month
- `App::load_dashboard_data()` - Fetch and structure all dashboard data

---

## Layout Considerations

### Desktop Terminal (80+ columns)
- Full dashboard with all sections
- 3-column layout possible
- Detailed category bars

### Narrow Terminal (40-60 columns)
- Stacked sections
- Simplified bars
- Truncated text

### Implementation Approach
- Use Ratatui's constraint system
- Test on 80x24 (standard terminal)
- Support resize events

---

## Estimated Total Time: 4-6 hours

Breakdown:
- Dashboard Model: 1-1.5 hours
- Dashboard Rendering: 1.5-2 hours
- Home Tab Integration: 0.5-1 hour
- Testing & Polish: 1-1.5 hours

---

## Next Phases (Post 3.6)

### Phase 3.7: Search Auto-trigger
Automatically trigger category/account search on typing pause (500ms).

**Features:**
- Search results appear automatically
- Reduced keyboard navigation needed
- Better user experience for forms

### Phase 3.8: Data Export
Export transactions to CSV/JSON formats.

**Features:**
- Export filtered records
- Include categories and splits
- Timestamped exports
- Multiple format support

### Phase 4: Advanced Features (Out of Scope)
- Data import from CSV
- Multi-currency support
- Recurring transactions
- Split tracking enhancements

---

## References

- **STATUS.md** - Current project status
- **PHASE_3_5_SUMMARY.md** - Form validation completion
- **DATABASE.md** - Database schema and query reference
- **src/app.rs** - App struct and state management
- **src/ui.rs** - UI rendering components
- **src/db.rs** - Database methods

---

## Notes

- Dashboard data should cache during display (avoid repeated queries)
- Support refresh with 'r' key (consistent with Insights/Trends tabs)
- Gracefully handle missing data (no transactions, no budgets, etc.)
- Color scheme follows existing Ghost in the Shell theme
- All calculations use cents-based amounts (existing standard)

---

## TDD Approach

Following AGENTS.md principles:
1. Write failing test for each feature
2. Implement minimal code to pass
3. Refactor only when tests are green
4. Commit after each successful test set
5. Format and lint before committing


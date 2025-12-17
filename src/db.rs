use rusqlite::{Connection, OptionalExtension, Result, params};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

#[allow(dead_code)]
impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        Ok(Self { conn })
    }

    /// Get reference to underlying connection for transactions
    #[allow(dead_code)]
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn init(&self) -> Result<()> {
        // Accounts
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS accounts (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                type TEXT NOT NULL,
                active BOOLEAN NOT NULL DEFAULT 1,
                initial_balance INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )?;

        // Categories
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                parent_id INTEGER,
                nature TEXT NOT NULL DEFAULT 'Want',
                FOREIGN KEY(parent_id) REFERENCES categories(id)
            )",
            [],
        )?;

        // Migrations for existing databases
        let _ = self.conn.execute(
            "ALTER TABLE accounts ADD COLUMN initial_balance INTEGER NOT NULL DEFAULT 0",
            [],
        ); // Ignore error if column already exists

        let _ = self.conn.execute(
            "ALTER TABLE categories ADD COLUMN nature TEXT NOT NULL DEFAULT 'Want'",
            [],
        ); // Ignore error if column already exists

        // People
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS people (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL
            )",
            [],
        )?;

        // Records
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS records (
                id INTEGER PRIMARY KEY,
                date TEXT NOT NULL,
                payee_id INTEGER,
                note TEXT,
                FOREIGN KEY(payee_id) REFERENCES people(id)
            )",
            [],
        )?;

        // Splits
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS splits (
                id INTEGER PRIMARY KEY,
                record_id INTEGER NOT NULL,
                category_id INTEGER,
                account_id INTEGER,
                amount INTEGER NOT NULL, -- Stored in cents
                memo TEXT,
                transfer_related_record_id INTEGER,
                FOREIGN KEY(record_id) REFERENCES records(id) ON DELETE CASCADE,
                FOREIGN KEY(category_id) REFERENCES categories(id),
                FOREIGN KEY(account_id) REFERENCES accounts(id)
            )",
            [],
        )?;

        // Budgets
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS budgets (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                category_id INTEGER,
                amount INTEGER NOT NULL,
                period TEXT NOT NULL,
                FOREIGN KEY(category_id) REFERENCES categories(id)
            )",
            [],
        )?;

        // Record Templates
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS record_templates (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                frequency TEXT NOT NULL
            )",
            [],
        )?;

        Ok(())
    }

    // Accounts
    pub fn create_account(&self, name: &str, type_: &str, initial_balance: i64) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO accounts (name, type, initial_balance) VALUES (?1, ?2, ?3)",
            (name, type_, initial_balance),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_accounts(&self) -> Result<Vec<crate::models::Account>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, type, active, initial_balance FROM accounts")?;
        let account_iter = stmt.query_map([], |row| {
            Ok(crate::models::Account {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                type_: row.get(2)?,
                active: row.get(3)?,
                initial_balance: row.get(4)?,
            })
        })?;

        let mut accounts = Vec::new();
        for account in account_iter {
            accounts.push(account?);
        }
        Ok(accounts)
    }

    // Categories
    pub fn create_category(
        &self,
        name: &str,
        parent_id: Option<i64>,
        nature: crate::models::CategoryNature,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO categories (name, parent_id, nature) VALUES (?1, ?2, ?3)",
            (name, parent_id, nature.as_str()),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_categories(&self) -> Result<Vec<crate::models::Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, parent_id, nature FROM categories")?;
        let cat_iter = stmt.query_map([], |row| {
            let nature_str: String = row.get(3)?;
            Ok(crate::models::Category {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                parent_id: row.get(2)?,
                nature: nature_str
                    .parse()
                    .unwrap_or(crate::models::CategoryNature::Want),
            })
        })?;

        let mut categories = Vec::new();
        for cat in cat_iter {
            categories.push(cat?);
        }
        Ok(categories)
    }

    // People
    pub fn create_person(&self, name: &str) -> Result<i64> {
        self.conn
            .execute("INSERT INTO people (name) VALUES (?1)", (name,))?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_people(&self) -> Result<Vec<crate::models::Person>> {
        let mut stmt = self.conn.prepare("SELECT id, name FROM people")?;
        let person_iter = stmt.query_map([], |row| {
            Ok(crate::models::Person {
                id: Some(row.get(0)?),
                name: row.get(1)?,
            })
        })?;

        let mut people = Vec::new();
        for person in person_iter {
            people.push(person?);
        }
        Ok(people)
    }

    // Records & Splits
    pub fn create_transaction(
        &mut self,
        date: &str,
        payee_id: Option<i64>,
        note: Option<&str>,
        splits: Vec<crate::models::Split>,
    ) -> Result<i64> {
        let tx = self.conn.transaction()?;

        // 1. Insert Record
        tx.execute(
            "INSERT INTO records (date, payee_id, note) VALUES (?1, ?2, ?3)",
            (date, payee_id, note),
        )?;
        let record_id = tx.last_insert_rowid();

        // 2. Insert Splits
        for mut split in splits {
            // Ensure split has the correct record_id
            split.record_id = record_id;
            tx.execute(
                "INSERT INTO splits (record_id, category_id, account_id, amount, memo, transfer_related_record_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    split.record_id,
                    split.category_id,
                    split.account_id,
                    split.amount,
                    split.memo,
                    split.transfer_related_record_id,
                ),
            )?;
        }

        tx.commit()?;
        Ok(record_id)
    }

    pub fn get_recent_records(
        &self,
        limit: usize,
    ) -> Result<Vec<(crate::models::Record, Vec<crate::models::Split>)>> {
        // Fetch records
        let mut stmt = self.conn.prepare(
            "SELECT id, date, payee_id, note FROM records ORDER BY date DESC, id DESC LIMIT ?1",
        )?;

        // This is N+1, but for a local app with small limits (e.g. 50) it's fine and simpler than complex joining/grouping in one query
        let record_iter = stmt.query_map([limit], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        })?;

        let mut results = Vec::new();
        let mut split_stmt = self.conn.prepare(
            "SELECT id, record_id, category_id, account_id, amount, memo, transfer_related_record_id
             FROM splits WHERE record_id = ?1",
        )?;

        for record_res in record_iter {
            let record = record_res?;
            let record_id = record.id.unwrap();

            let split_iter = split_stmt.query_map([record_id], |row| {
                Ok(crate::models::Split {
                    id: Some(row.get(0)?),
                    record_id: row.get(1)?,
                    category_id: row.get(2)?,
                    account_id: row.get(3)?,
                    amount: row.get(4)?,
                    memo: row.get(5)?,
                    transfer_related_record_id: row.get(6)?,
                })
            })?;

            let mut splits = Vec::new();
            for split in split_iter {
                splits.push(split?);
            }

            results.push((record, splits));
        }

        Ok(results)
    }

    // Budgets
    pub fn create_budget(
        &self,
        name: &str,
        category_id: Option<i64>,
        amount: i64,
        period: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO budgets (name, category_id, amount, period) VALUES (?1, ?2, ?3, ?4)",
            (name, category_id, amount, period),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_budgets(&self) -> Result<Vec<crate::models::Budget>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, category_id, amount, period FROM budgets")?;
        let budget_iter = stmt.query_map([], |row| {
            Ok(crate::models::Budget {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                category_id: row.get(2)?,
                amount: row.get(3)?,
                period: row.get(4)?,
            })
        })?;

        let mut budgets = Vec::new();
        for budget in budget_iter {
            budgets.push(budget?);
        }
        Ok(budgets)
    }

    // Additional Query Methods

    /// Get a single account by ID
    pub fn get_account(&self, id: i64) -> Result<Option<crate::models::Account>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, type, active, initial_balance FROM accounts WHERE id = ?1",
        )?;
        let account = stmt.query_row([id], |row| {
            Ok(crate::models::Account {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                type_: row.get(2)?,
                active: row.get(3)?,
                initial_balance: row.get(4)?,
            })
        });

        match account {
            Ok(a) => Ok(Some(a)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Get a single category by ID
    pub fn get_category(&self, id: i64) -> Result<Option<crate::models::Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, parent_id, nature FROM categories WHERE id = ?1")?;
        let category = stmt.query_row([id], |row| {
            let nature_str: String = row.get(3)?;
            Ok(crate::models::Category {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                parent_id: row.get(2)?,
                nature: nature_str
                    .parse()
                    .unwrap_or(crate::models::CategoryNature::Want),
            })
        });

        match category {
            Ok(c) => Ok(Some(c)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Get a single person by ID
    pub fn get_person(&self, id: i64) -> Result<Option<crate::models::Person>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM people WHERE id = ?1")?;
        let person = stmt.query_row([id], |row| {
            Ok(crate::models::Person {
                id: Some(row.get(0)?),
                name: row.get(1)?,
            })
        });

        match person {
            Ok(p) => Ok(Some(p)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Get a single record by ID with all its splits
    pub fn get_record(
        &self,
        id: i64,
    ) -> Result<Option<(crate::models::Record, Vec<crate::models::Split>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, date, payee_id, note FROM records WHERE id = ?1")?;

        let record = stmt.query_row([id], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        });

        match record {
            Ok(record) => {
                let record_id = record.id.unwrap();
                let mut split_stmt = self.conn.prepare(
                    "SELECT id, record_id, category_id, account_id, amount, memo, transfer_related_record_id
                     FROM splits WHERE record_id = ?1",
                )?;

                let split_iter = split_stmt.query_map([record_id], |row| {
                    Ok(crate::models::Split {
                        id: Some(row.get(0)?),
                        record_id: row.get(1)?,
                        category_id: row.get(2)?,
                        account_id: row.get(3)?,
                        amount: row.get(4)?,
                        memo: row.get(5)?,
                        transfer_related_record_id: row.get(6)?,
                    })
                })?;

                let mut splits = Vec::new();
                for split in split_iter {
                    splits.push(split?);
                }

                Ok(Some((record, splits)))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Update an account
    pub fn update_account(
        &self,
        id: i64,
        name: &str,
        active: bool,
        initial_balance: i64,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE accounts SET name = ?1, active = ?2, initial_balance = ?3 WHERE id = ?4",
            params![name, active, initial_balance, id],
        )?;
        Ok(())
    }

    /// Update a category
    pub fn update_category(
        &self,
        id: i64,
        name: &str,
        parent_id: Option<i64>,
        nature: crate::models::CategoryNature,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE categories SET name = ?1, parent_id = ?2, nature = ?3 WHERE id = ?4",
            params![name, parent_id, nature.as_str(), id],
        )?;
        Ok(())
    }

    /// Update a person
    pub fn update_person(&self, id: i64, name: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE people SET name = ?1 WHERE id = ?2",
            params![name, id],
        )?;
        Ok(())
    }

    /// Delete an account
    pub fn delete_account(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM accounts WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Delete a category (cascades to records/splits)
    pub fn delete_category(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM categories WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Delete a person
    pub fn delete_person(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM people WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Delete a record and its splits
    pub fn delete_record(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM records WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Get records by date range
    pub fn get_records_by_date(
        &self,
        start_date: &str,
        end_date: &str,
        limit: usize,
    ) -> Result<Vec<(crate::models::Record, Vec<crate::models::Split>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, payee_id, note FROM records
             WHERE date >= ?1 AND date <= ?2
             ORDER BY date DESC, id DESC
             LIMIT ?3",
        )?;

        let record_iter = stmt.query_map(params![start_date, end_date, limit], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        })?;

        let mut results = Vec::new();
        for record_res in record_iter {
            let record = record_res?;
            let record_id = record.id.unwrap();

            let mut split_stmt = self.conn.prepare(
                "SELECT id, record_id, category_id, account_id, amount, memo, transfer_related_record_id
                 FROM splits WHERE record_id = ?1",
            )?;

            let split_iter = split_stmt.query_map([record_id], |row| {
                Ok(crate::models::Split {
                    id: Some(row.get(0)?),
                    record_id: row.get(1)?,
                    category_id: row.get(2)?,
                    account_id: row.get(3)?,
                    amount: row.get(4)?,
                    memo: row.get(5)?,
                    transfer_related_record_id: row.get(6)?,
                })
            })?;

            let mut splits = Vec::new();
            for split in split_iter {
                splits.push(split?);
            }

            results.push((record, splits));
        }

        Ok(results)
    }

    /// Get records by account
    pub fn get_records_by_account(
        &self,
        account_id: i64,
        limit: usize,
    ) -> Result<Vec<(crate::models::Record, Vec<crate::models::Split>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT r.id, r.date, r.payee_id, r.note
             FROM records r
             JOIN splits s ON r.id = s.record_id
             WHERE s.account_id = ?1
             ORDER BY r.date DESC, r.id DESC
             LIMIT ?2",
        )?;

        let record_iter = stmt.query_map(params![account_id, limit], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        })?;

        let mut results = Vec::new();
        for record_res in record_iter {
            let record = record_res?;
            let record_id = record.id.unwrap();

            let mut split_stmt = self.conn.prepare(
                "SELECT id, record_id, category_id, account_id, amount, memo, transfer_related_record_id
                 FROM splits WHERE record_id = ?1",
            )?;

            let split_iter = split_stmt.query_map([record_id], |row| {
                Ok(crate::models::Split {
                    id: Some(row.get(0)?),
                    record_id: row.get(1)?,
                    category_id: row.get(2)?,
                    account_id: row.get(3)?,
                    amount: row.get(4)?,
                    memo: row.get(5)?,
                    transfer_related_record_id: row.get(6)?,
                })
            })?;

            let mut splits = Vec::new();
            for split in split_iter {
                splits.push(split?);
            }

            results.push((record, splits));
        }

        Ok(results)
    }

    /// Get total spending by category, optionally filtering by nature
    pub fn get_spending_by_category(
        &self,
        start_date: &str,
        end_date: &str,
        nature_filter: Option<crate::models::CategoryNature>,
    ) -> Result<Vec<crate::models::CategorySpending>> {
        let mut sql = String::from(
            "SELECT s.category_id, COALESCE(c.name, 'Uncategorized'), SUM(ABS(s.amount)) as total
             FROM splits s
             LEFT JOIN categories c ON s.category_id = c.id
             LEFT JOIN records r ON s.record_id = r.id
             WHERE r.date >= ?1 AND r.date <= ?2",
        );

        match nature_filter {
            Some(nature) => {
                sql.push_str(&format!(" AND c.nature = '{}'", nature.as_str()));
            }
            None => {
                // Default to excluding Income for "spending" views if no filter provided
                sql.push_str(" AND (c.nature IS NULL OR c.nature != 'Income')");
            }
        }

        sql.push_str(" GROUP BY s.category_id ORDER BY total DESC");

        let mut stmt = self.conn.prepare(&sql)?;
        let iter = stmt.query_map(params![start_date, end_date], |row| {
            Ok(crate::models::CategorySpending {
                category_id: row.get(0)?,
                category_name: row.get(1)?,
                total_amount: row.get(2)?,
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            results.push(item?);
        }
        Ok(results)
    }

    /// Get total amount for a period, optionally filtering by nature
    pub fn get_period_total(
        &self,
        start_date: &str,
        end_date: &str,
        nature_filter: Option<crate::models::CategoryNature>,
    ) -> Result<i64> {
        let mut sql = String::from(
            "SELECT SUM(ABS(s.amount))
             FROM splits s
             LEFT JOIN categories c ON s.category_id = c.id
             LEFT JOIN records r ON s.record_id = r.id
             WHERE r.date >= ?1 AND r.date <= ?2",
        );

        if let Some(nature) = &nature_filter {
            sql.push_str(&format!(" AND c.nature = '{}'", nature.as_str()));
        }

        let mut stmt = self.conn.prepare(&sql)?;
        let total: Option<i64> = stmt.query_row(params![start_date, end_date], |row| row.get(0))?;
        Ok(total.unwrap_or(0))
    }

    /// Get cumulative daily spending for a given month (YYYY-MM)
    pub fn get_daily_spending(&self, month: &str) -> Result<Vec<(u32, i64)>> {
        // We want to sum all spending up to each day of the month
        let mut stmt = self.conn.prepare(
            "SELECT CAST(SUBSTR(r.date, 9, 2) AS INTEGER) as day, SUM(ABS(s.amount))
             FROM splits s
             JOIN records r ON s.record_id = r.id
             LEFT JOIN categories c ON s.category_id = c.id
             WHERE SUBSTR(r.date, 1, 7) = ?1
             AND (c.nature IS NULL OR c.nature != 'Income')
             GROUP BY day
             ORDER BY day ASC",
        )?;

        let iter = stmt.query_map([month], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, i64>(1)?))
        })?;

        let mut daily_totals = std::collections::HashMap::new();
        for item in iter {
            let (day, amount) = item?;
            daily_totals.insert(day, amount);
        }

        let mut cumulative = Vec::new();
        let mut current_total = 0;

        // Get number of days in the month (simplified: max 31)
        for day in 1..=31 {
            if let Some(total) = daily_totals.get(&day) {
                current_total += total;
            }
            cumulative.push((day, current_total));
        }

        Ok(cumulative)
    }

    /// Get monthly spending trends
    pub fn get_monthly_trends(&self) -> Result<Vec<crate::models::TrendData>> {
        let mut stmt = self.conn.prepare(
            "SELECT
                SUBSTR(r.date, 1, 7) as month,
                SUM(ABS(s.amount)) as total_spending,
                COUNT(DISTINCT r.id) as transaction_count
             FROM splits s
             JOIN records r ON s.record_id = r.id
             LEFT JOIN categories c ON s.category_id = c.id
             WHERE (c.nature IS NULL OR c.nature != 'Income')
             GROUP BY SUBSTR(r.date, 1, 7)
             ORDER BY SUBSTR(r.date, 1, 7) DESC",
        )?;

        let iter = stmt.query_map([], |row| {
            Ok(crate::models::TrendData {
                period: row.get(0)?,
                total_spending: row.get(1)?,
                transaction_count: row.get(2)?,
                daily_spending: Vec::new(), // Populated below
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            let mut trend = item?;
            // Fetch daily spending for this trend's month
            if let Ok(daily) = self.get_daily_spending(&trend.period) {
                trend.daily_spending = daily;
            }
            results.push(trend);
        }
        Ok(results)
    }

    /// Get budget vs actual comparisons for a date range
    pub fn get_budget_comparisons(
        &self,
        start_date: &str,
        end_date: &str,
    ) -> Result<Vec<crate::models::BudgetComparison>> {
        let mut stmt = self.conn.prepare(
            "SELECT
                b.id,
                b.name,
                COALESCE(c.name, 'Uncategorized'),
                b.amount,
                COALESCE((
                    SELECT SUM(ABS(s.amount))
                    FROM splits s
                    JOIN records r ON s.record_id = r.id
                    WHERE s.category_id = b.category_id
                      AND r.date >= ?1 AND r.date <= ?2
                ), 0),
                b.period
             FROM budgets b
             LEFT JOIN categories c ON b.category_id = c.id
             ORDER BY b.name ASC",
        )?;

        let iter = stmt.query_map(params![start_date, end_date], |row| {
            Ok(crate::models::BudgetComparison {
                budget_id: row.get(0)?,
                budget_name: row.get(1)?,
                category_name: row.get(2)?,
                budget_limit: row.get(3)?,
                actual_spending: row.get(4)?,
                period: row.get(5)?,
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            results.push(item?);
        }
        Ok(results)
    }

    // Autocomplete & Search Methods

    /// Search categories by name prefix (case-insensitive)
    pub fn search_categories(
        &self,
        search: &str,
        limit: usize,
    ) -> Result<Vec<crate::models::Category>> {
        let pattern = format!("%{}%", search);
        let mut stmt = self.conn.prepare(
            "SELECT id, name, parent_id, nature FROM categories
             WHERE LOWER(name) LIKE LOWER(?1)
             ORDER BY name ASC
             LIMIT ?2",
        )?;

        let iter = stmt.query_map(params![pattern, limit], |row| {
            let nature_str: String = row.get(3)?;
            Ok(crate::models::Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                nature: nature_str
                    .parse()
                    .unwrap_or(crate::models::CategoryNature::Want),
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            results.push(item?);
        }
        Ok(results)
    }

    /// Search accounts by name (case-insensitive)
    pub fn search_accounts(
        &self,
        search: &str,
        limit: usize,
    ) -> Result<Vec<crate::models::Account>> {
        let pattern = format!("%{}%", search);
        let mut stmt = self.conn.prepare(
            "SELECT id, name, type, active, initial_balance FROM accounts
             WHERE LOWER(name) LIKE LOWER(?1)
             ORDER BY name ASC
             LIMIT ?2",
        )?;

        let iter = stmt.query_map(params![pattern, limit], |row| {
            Ok(crate::models::Account {
                id: row.get(0)?,
                name: row.get(1)?,
                type_: row.get(2)?,
                active: row.get(3)?,
                initial_balance: row.get(4)?,
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            results.push(item?);
        }
        Ok(results)
    }

    /// Search people by name (case-insensitive)
    pub fn search_people(&self, search: &str, limit: usize) -> Result<Vec<crate::models::Person>> {
        let pattern = format!("%{}%", search);
        let mut stmt = self.conn.prepare(
            "SELECT id, name FROM people
             WHERE LOWER(name) LIKE LOWER(?1)
             ORDER BY name ASC
             LIMIT ?2",
        )?;

        let iter = stmt.query_map(params![pattern, limit], |row| {
            Ok(crate::models::Person {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;

        let mut results = Vec::new();
        for item in iter {
            results.push(item?);
        }
        Ok(results)
    }

    // Record Templates
    pub fn create_record_template(
        &self,
        name: &str,
        description: Option<&str>,
        frequency: &str,
    ) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO record_templates (name, description, frequency) VALUES (?1, ?2, ?3)",
            (name, description, frequency),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_record_template(&self, id: i64) -> Result<Option<crate::models::RecordTemplate>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, description, frequency FROM record_templates WHERE id = ?1",
        )?;
        let template = stmt
            .query_row([id], |row| {
                Ok(crate::models::RecordTemplate {
                    id: Some(row.get(0)?),
                    name: row.get(1)?,
                    description: row.get(2)?,
                    frequency: row.get(3)?,
                })
            })
            .optional()?;
        Ok(template)
    }

    pub fn get_record_templates(&self) -> Result<Vec<crate::models::RecordTemplate>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, description, frequency FROM record_templates")?;
        let template_iter = stmt.query_map([], |row| {
            Ok(crate::models::RecordTemplate {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                description: row.get(2)?,
                frequency: row.get(3)?,
            })
        })?;

        let mut templates = Vec::new();
        for template in template_iter {
            templates.push(template?);
        }
        Ok(templates)
    }

    pub fn update_record_template(
        &self,
        id: i64,
        name: &str,
        description: Option<&str>,
        frequency: &str,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE record_templates SET name = ?1, description = ?2, frequency = ?3 WHERE id = ?4",
            (name, description, frequency, id),
        )?;
        Ok(())
    }

    pub fn delete_record_template(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM record_templates WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Get records filtered by note/description (substring match)
    pub fn get_records_by_note(
        &self,
        note_fragment: &str,
        limit: usize,
    ) -> Result<Vec<(crate::models::Record, Vec<crate::models::Split>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, date, payee_id, note FROM records
             WHERE note LIKE ?1
             ORDER BY date DESC
             LIMIT ?2",
        )?;

        let search_pattern = format!("%{}%", note_fragment);
        let record_iter = stmt.query_map(params![search_pattern, limit as i64], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        })?;

        let mut results = Vec::new();
        for record_result in record_iter {
            let record = record_result?;
            if let Some(record_id) = record.id {
                let splits = self.get_splits_for_record(record_id)?;
                results.push((record, splits));
            }
        }

        Ok(results)
    }

    /// Get records within amount range
    pub fn get_records_by_amount_range(
        &self,
        min_cents: i64,
        max_cents: i64,
        limit: usize,
    ) -> Result<Vec<(crate::models::Record, Vec<crate::models::Split>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT r.id, r.date, r.payee_id, r.note
             FROM records r
             JOIN splits s ON r.id = s.record_id
             WHERE ABS(s.amount) >= ?1 AND ABS(s.amount) <= ?2
             ORDER BY r.date DESC
             LIMIT ?3",
        )?;

        let record_iter = stmt.query_map(params![min_cents, max_cents, limit as i64], |row| {
            Ok(crate::models::Record {
                id: Some(row.get(0)?),
                date: row.get(1)?,
                payee_id: row.get(2)?,
                note: row.get(3)?,
            })
        })?;

        let mut results = Vec::new();
        for record_result in record_iter {
            let record = record_result?;
            if let Some(record_id) = record.id {
                let splits = self.get_splits_for_record(record_id)?;
                results.push((record, splits));
            }
        }

        Ok(results)
    }

    /// Helper: Get all splits for a record
    fn get_splits_for_record(&self, record_id: i64) -> Result<Vec<crate::models::Split>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, record_id, category_id, account_id, amount, memo, transfer_related_record_id
             FROM splits WHERE record_id = ?1",
        )?;

        let split_iter = stmt.query_map([record_id], |row| {
            Ok(crate::models::Split {
                id: Some(row.get(0)?),
                record_id: row.get(1)?,
                category_id: row.get(2)?,
                account_id: row.get(3)?,
                amount: row.get(4)?,
                memo: row.get(5)?,
                transfer_related_record_id: row.get(6)?,
            })
        })?;

        let mut splits = Vec::new();
        for split in split_iter {
            splits.push(split?);
        }
        Ok(splits)
    }
}

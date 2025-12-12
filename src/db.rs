use rusqlite::{Connection, Result};
use std::path::Path;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        // Enable foreign keys
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        Ok(Self { conn })
    }

    pub fn init(&self) -> Result<()> {
        // Accounts
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS accounts (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                type TEXT NOT NULL,
                active BOOLEAN NOT NULL DEFAULT 1
            )",
            [],
        )?;

        // Categories
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                parent_id INTEGER,
                FOREIGN KEY(parent_id) REFERENCES categories(id)
            )",
            [],
        )?;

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

        Ok(())
    }

    // Accounts
    pub fn create_account(&self, name: &str, type_: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO accounts (name, type) VALUES (?1, ?2)",
            (name, type_),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_accounts(&self) -> Result<Vec<crate::models::Account>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, type, active FROM accounts")?;
        let account_iter = stmt.query_map([], |row| {
            Ok(crate::models::Account {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                type_: row.get(2)?,
                active: row.get(3)?,
            })
        })?;

        let mut accounts = Vec::new();
        for account in account_iter {
            accounts.push(account?);
        }
        Ok(accounts)
    }

    // Categories
    pub fn create_category(&self, name: &str, parent_id: Option<i64>) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO categories (name, parent_id) VALUES (?1, ?2)",
            (name, parent_id),
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn get_categories(&self) -> Result<Vec<crate::models::Category>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, parent_id FROM categories")?;
        let cat_iter = stmt.query_map([], |row| {
            Ok(crate::models::Category {
                id: Some(row.get(0)?),
                name: row.get(1)?,
                parent_id: row.get(2)?,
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
        for record_res in record_iter {
            let record = record_res?;
            let record_id = record.id.unwrap();

            // Fetch splits for this record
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
}

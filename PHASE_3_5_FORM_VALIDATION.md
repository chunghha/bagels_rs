# Phase 3.5: Form Validation & Error Feedback

## Executive Summary

Phase 3.5 integrates the validation framework (from Phase 2.2) into the UI, providing real-time input validation with clear error messages. Users will see validation feedback when entering invalid data, preventing invalid submissions and guiding correct input format.

---

## Objectives

1. **Add validation state to App struct** - Track validation errors for each form
2. **Integrate validators into input handlers** - Validate on form submission
3. **Display error messages in modals** - Show validation feedback to users
4. **Prevent invalid submissions** - Block form submission until valid
5. **Clear errors on re-input** - Fresh error state when user corrects input

---

## Current State

### Phase 2.2 Validators (Complete)
✅ `validate_date()` - ISO 8601 format (YYYY-MM-DD)
✅ `validate_amount()` - Positive integers (cents)
✅ `validate_frequency()` - Must be one of: once, daily, weekly, monthly
✅ `ValidationError` - Descriptive error messages

### Phase 3.4 Search Integration (Complete)
✅ Search results display in modals
✅ Keyboard navigation for selection
✅ Selected values populate form fields

### What's Missing
❌ Validation on form submission
❌ Error display in UI modals
❌ Field highlighting for errors
❌ Validation feedback loops
❌ Help text for required formats

---

## Implementation Plan

### 1. App State (src/app.rs)

Add validation error tracking to App struct:

```rust
pub struct App {
    // ... existing fields ...
    
    // Validation state
    pub validation_error: Option<String>,
    pub validation_field: Option<String>, // Which field has the error
}

impl App {
    pub fn clear_validation_error(&mut self) {
        self.validation_error = None;
        self.validation_field = None;
    }
    
    pub fn set_validation_error(&mut self, field: &str, message: String) {
        self.validation_error = Some(message);
        self.validation_field = Some(field.to_string());
    }
    
    pub fn has_validation_error(&self) -> bool {
        self.validation_error.is_some()
    }
}
```

### 2. Input Validation Methods (src/app.rs)

Create validation methods for each form type:

```rust
impl App {
    pub fn validate_and_create_account(&mut self, name: &str) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err("Account name is required".to_string());
        }
        if name.len() > 50 {
            return Err("Account name must be 50 characters or less".to_string());
        }
        // Create account in database
        self.db.create_account(name, "checking", "active")
            .map_err(|e| format!("Failed to create account: {}", e))
    }
    
    pub fn validate_and_create_category(&mut self, name: &str, parent_id: Option<i64>) -> Result<(), String> {
        if name.trim().is_empty() {
            return Err("Category name is required".to_string());
        }
        if name.len() > 50 {
            return Err("Category name must be 50 characters or less".to_string());
        }
        self.db.create_category(name, parent_id)
            .map_err(|e| format!("Failed to create category: {}", e))
    }
    
    pub fn validate_and_create_record(&mut self, 
                                     date: &str,
                                     amount: &str,
                                     note: &str,
                                     account_id: i64,
                                     category_id: i64) -> Result<(), String> {
        // Validate date
        let validated_date = validate_date(date)
            .map_err(|e| format!("Invalid date: {}", e))?;
        
        // Validate amount
        let validated_amount = validate_amount(amount)
            .map_err(|e| format!("Invalid amount: {}", e))?;
        
        // Validate note
        if note.len() > 200 {
            return Err("Note must be 200 characters or less".to_string());
        }
        
        // Create record
        self.db.create_record(&validated_date, validated_amount, note, account_id, category_id)
            .map_err(|e| format!("Failed to create record: {}", e))
    }
}
```

### 3. Input Handler Updates (src/tui.rs)

Modify form submission handlers to validate:

```rust
// In handle_input() for AddAccount modal
Event::Key(KeyEvent { code: KeyCode::Enter, .. }) if state.modal_type == ModalType::AddAccount => {
    if let Some(error) = app.validate_and_create_account(&state.input) {
        app.set_validation_error("name", error);
        // Modal stays open, error displayed
    } else {
        app.clear_validation_error();
        // Clear modal and refresh data
        state.modal_type = ModalType::None;
        state.input.clear();
        app.refresh_accounts();
    }
}

// In handle_input() for AddRecord modal
Event::Key(KeyEvent { code: KeyCode::Enter, .. }) if state.modal_type == ModalType::AddRecord => {
    let parts: Vec<&str> = state.input.split(';').collect();
    
    if parts.len() != 4 {
        app.set_validation_error("input", "Format: date; amount; note; category".to_string());
        return;
    }
    
    match app.validate_and_create_record(parts[0], parts[1], parts[2], /* account_id */, /* cat_id */) {
        Ok(_) => {
            app.clear_validation_error();
            state.modal_type = ModalType::None;
            state.input.clear();
            app.refresh_records();
        }
        Err(e) => {
            app.set_validation_error("input", e);
        }
    }
}
```

### 4. UI Display (src/ui.rs)

Update modals to show validation errors:

```rust
fn render_add_account_modal(frame: &mut Frame, app: &App, state: &State) {
    let modal_rect = Rect {
        x: 10,
        y: 5,
        width: 60,
        height: 12,
    };
    
    let inner = Rect {
        x: modal_rect.x + 1,
        y: modal_rect.y + 1,
        width: modal_rect.width - 2,
        height: modal_rect.height - 2,
    };
    
    // Modal background and border
    let border_color = if app.has_validation_error() {
        Color::Red  // Red border on error
    } else {
        Color::Cyan
    };
    
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title("Add Account");
    
    frame.render_widget(block, modal_rect);
    
    // Render input field
    let input_style = if app.validation_field.as_ref().map_or(false, |f| f == "name") {
        Style::default().fg(Color::Red)  // Red text on error
    } else {
        Style::default().fg(Color::White)
    };
    
    let input_widget = Paragraph::new(state.input.clone())
        .style(input_style);
    
    frame.render_widget(input_widget, Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: 1,
    });
    
    // Render error message if present
    if let Some(error) = &app.validation_error {
        let error_widget = Paragraph::new(error.clone())
            .style(Style::default().fg(Color::Red));
        
        frame.render_widget(error_widget, Rect {
            x: inner.x,
            y: inner.y + 2,
            width: inner.width,
            height: 3,
        });
    } else {
        // Show hint text
        let hint = Paragraph::new("Enter account name and press Enter")
            .style(Style::default().fg(Color::Gray));
        
        frame.render_widget(hint, Rect {
            x: inner.x,
            y: inner.y + 2,
            width: inner.width,
            height: 2,
        });
    }
}
```

### 5. Clear Errors on Input

Update input handlers to clear validation errors when user starts typing:

```rust
Event::Key(KeyEvent { code: KeyCode::Char(c), .. }) => {
    app.clear_validation_error(); // Clear error when user corrects input
    state.input.push(c);
}

Event::Key(KeyEvent { code: KeyCode::Backspace, .. }) => {
    app.clear_validation_error();
    state.input.pop();
}
```

---

## Test Plan

### Unit Tests (validation_tests.rs - already passing)
✅ `test_validate_date_valid`
✅ `test_validate_date_invalid_format`
✅ `test_validate_amount_valid`
✅ `test_validate_amount_invalid`
✅ `test_validate_frequency_valid`
✅ `test_validate_frequency_invalid`
✅ `test_validation_error_display`

### Integration Tests (integration_tests.rs - new)

1. **test_app_validate_account_name_required** - Empty name rejected
2. **test_app_validate_account_name_too_long** - Name > 50 chars rejected
3. **test_app_validate_record_invalid_date** - Invalid date format rejected
4. **test_app_validate_record_invalid_amount** - Non-numeric amount rejected
5. **test_app_validate_record_note_too_long** - Note > 200 chars rejected
6. **test_app_clear_validation_on_input** - Error cleared when user types
7. **test_app_validate_and_create_account_success** - Valid account created
8. **test_app_validate_and_create_category_success** - Valid category created
9. **test_app_validate_and_create_record_success** - Valid record created
10. **test_validation_error_display_in_modal** - Error message appears in UI

---

## Implementation Steps

### Step 1: Add Validation State to App
- [ ] Add `validation_error` and `validation_field` fields
- [ ] Implement `clear_validation_error()` method
- [ ] Implement `set_validation_error()` method
- [ ] Implement `has_validation_error()` method

### Step 2: Create Validation Methods
- [ ] `validate_and_create_account()`
- [ ] `validate_and_create_category()`
- [ ] `validate_and_create_person()`
- [ ] `validate_and_create_record()`
- [ ] `validate_and_create_budget()`

### Step 3: Update Input Handlers
- [ ] AddAccount form - validate on Enter
- [ ] AddCategory form - validate on Enter
- [ ] AddPerson form - validate on Enter
- [ ] AddRecord form - validate on Enter
- [ ] AddBudget form - validate on Enter
- [ ] Clear error on input change

### Step 4: Update UI Rendering
- [ ] Red border on modal with error
- [ ] Red text for error field
- [ ] Error message display in modal
- [ ] Hint text when no error

### Step 5: Write & Run Tests
- [ ] Unit tests for each validator (already exist)
- [ ] Integration tests for validation logic
- [ ] Manual testing of each form

---

## Success Criteria

- [ ] All 5 form types have validation
- [ ] Error messages are clear and helpful
- [ ] Invalid submissions blocked
- [ ] Errors display in red
- [ ] Errors clear when user corrects input
- [ ] 10+ new tests passing
- [ ] 48 + 10 = 58 total tests passing
- [ ] No regressions from Phase 3.4
- [ ] Code formatted with `rustfmt`
- [ ] Code passes `clippy` linter

---

## Files to Modify

1. **src/app.rs**
   - Add validation state fields
   - Add validation error methods
   - Add validation + create methods for each form

2. **src/tui.rs**
   - Update form submission handlers
   - Add error clearing on input

3. **src/ui.rs**
   - Update modal rendering for errors
   - Add error styling and display

4. **tests/integration_tests.rs**
   - Add 10 validation test cases

---

## Design Decisions

| Decision | Rationale |
|----------|-----------|
| Validation in App | Keeps validation logic separate from UI rendering |
| Error on submission | Cleaner than real-time validation |
| Red highlighting | Clear visual feedback consistent with theme |
| Modal stays open | User can correct and resubmit without reopening |
| Clear on input | Natural UX pattern, user sees feedback immediately |

---

## Key Considerations

### Error Messages
- Be specific about what's wrong (not just "invalid")
- Include expected format (e.g., "YYYY-MM-DD")
- Suggest how to fix (e.g., "Use cents, no dollar sign")

### User Experience
- Don't dismiss modal on error
- Allow quick correction and resubmission
- Show helpful hints when no error

### Testing
- Test each validation rule independently
- Test interaction between validation and UI
- Test edge cases (empty, too long, special chars)

---

## Timeline

**Estimated effort**: 4-6 hours

- **1 hour** - Add validation state and methods to App
- **1 hour** - Update input handlers with validation
- **1.5 hours** - Update UI modal rendering for errors
- **1.5 hours** - Write integration tests
- **1 hour** - Test, fix, and polish

---

## Next Phase (3.6)

After Phase 3.5, Phase 3.6 will enhance the Home/Dashboard tab with:
- Quick stats (balance, monthly spending)
- Budget status indicator
- Spending alerts
- Quick action shortcuts

---

## Sign-Off

**Status**: READY FOR IMPLEMENTATION

This document outlines complete Phase 3.5 implementation with TDD approach.

Next action: Write failing test for account name validation.

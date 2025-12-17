# Phase 3.7: Search Auto-Trigger - Planning Document

## Objective

Implement automatic search triggering when user pauses typing, eliminating the need for explicit search commands. Search results should appear automatically based on input after a short debounce period.

## Current State

**From Phase 3.4 (Search Integration):**
- `SearchResult` enum for unified search results
- Search methods: `search_categories()`, `search_accounts()`, `search_people()`
- Search results displayed in form modals
- Keyboard navigation (↑↓ arrows) for result selection
- Search manually triggered on demand

**Current Behavior (main.rs lines 126-140):**
```rust
KeyCode::Char(c) => {
    app.input_buffer.push(c);
    app.clear_validation_error();
    // Currently just clears search - no auto-trigger
    app.clear_search();
}
KeyCode::Backspace => {
    app.input_buffer.pop();
    app.clear_validation_error();
    app.clear_search();
}
```

## Design

### 1. Debounce Mechanism

Add to `App` struct in app.rs:
```rust
pub search_debounce_timer: Instant,
pub search_debounce_ms: u64,
```

**Purpose:** Track the last typing event. Auto-trigger search when:
- Time elapsed since last keystroke > debounce_ms
- Input buffer is not empty
- Modal is open (form context)

### 2. Context-Aware Search

Determine which search to trigger based on active modal:

| Modal Type | Search Method | Search Type |
|-----------|--------------|------------|
| AddCategory | `search_categories()` | Category search |
| AddAccount | `search_accounts()` | Account search |
| AddPerson | `search_people()` | Person search |
| AddRecord | Context-based | Category in notes field |

### 3. Main Loop Changes (main.rs)

Current poll interval: 250ms

**New Logic:**
1. On each `KeyCode::Char` or `KeyCode::Backspace`:
   - Update input_buffer
   - Update `search_debounce_timer = Instant::now()`
   - Do NOT trigger search immediately

2. On each poll (no key event):
   - Check if `Instant::now() - search_debounce_timer > Duration::from_millis(search_debounce_ms)`
   - If true AND in editing mode AND modal is open:
     - Trigger context-appropriate search
     - Extract search query from input_buffer
     - Update `search_results`

### 4. Auto-Search Behavior

**Trigger Conditions:**
- User is in `InputMode::Editing`
- A form modal is open
- Time since last keystroke >= 300ms (configurable)
- Input buffer is not empty
- Input buffer length >= 2 characters (minimum search length)

**Update Search:**
- Based on active modal type
- Using current input_buffer as query
- Maximum results: 5 (existing limit)

**Clearing Search:**
- When modal closes
- When input_buffer becomes empty
- Remain searchable as user continues typing

## Implementation Plan

### Phase 3.7.1: Add Debounce Infrastructure ✓ TDD
1. Write test: `test_search_debounce_tracks_time`
2. Add `search_debounce_timer: Instant` to App struct
3. Initialize to `Instant::now()` in `App::new()`

### Phase 3.7.2: Auto-Search Trigger ✓ TDD
1. Write test: `test_auto_search_triggers_on_pause`
2. Add helper method: `maybe_trigger_auto_search()`
3. Update main loop to call helper on each poll

### Phase 3.7.3: Context-Aware Dispatch ✓ TDD
1. Write test: `test_auto_search_respects_modal_context`
2. Add helper method: `get_search_context()` → SearchContext enum
3. Implement dispatch logic in `maybe_trigger_auto_search()`

### Phase 3.7.4: Minimum Length Validation ✓ TDD
1. Write test: `test_auto_search_respects_minimum_length`
2. Guard auto-search trigger with `input_buffer.len() >= 2`

## Code Changes Summary

### app.rs
**Add to App struct:**
```rust
search_debounce_timer: Instant,
search_debounce_ms: u64,
```

**Add methods:**
```rust
pub fn maybe_trigger_auto_search(&mut self)
pub fn get_search_context(&self) -> SearchContext
pub fn update_search_debounce_timer(&mut self)
```

**Modify:**
```rust
fn new() - initialize search_debounce_timer
```

### main.rs
**Modify run_app():**
```rust
// In main loop's no-event branch:
if !key_pressed {
    app.maybe_trigger_auto_search();
}

// In KeyCode::Char handler:
app.update_search_debounce_timer(); // instead of clear_search

// In KeyCode::Backspace handler:
app.update_search_debounce_timer();
```

### ui.rs
**No changes** - search results already displayed via `render_form_modal()`

## Test Plan

### New Tests (7 total)

1. `test_search_debounce_initialization` 
   - Verify debounce timer initialized to now

2. `test_auto_search_timing`
   - Verify search triggers after 300ms pause
   - Verify search does not trigger before pause

3. `test_auto_search_minimum_length`
   - Verify search triggers only with 2+ chars

4. `test_auto_search_category_context`
   - Verify category search in AddCategory modal

5. `test_auto_search_account_context`
   - Verify account search in AddAccount modal

6. `test_auto_search_person_context`
   - Verify person search in AddPerson modal

7. `test_auto_search_clears_below_minimum`
   - Verify search clears when input < 2 chars

## Expected Behavior

### User Experience

**Before Phase 3.7:**
```
User types: "groc" (one char at a time)
Search: Does NOT trigger, requires manual search
Results: Always empty in modals
```

**After Phase 3.7:**
```
User types: "g" (char 1) → No search (< 2 chars)
User types: "gr" → Wait 300ms → Search triggers automatically
Results: ["Groceries", "Grocery Store", ...] appear below input
User continues typing: "groc" → Search updates automatically
Results: ["Groceries"] (refined results)
User pauses: Results remain visible
User deletes chars: "gro" → Search updates
User deletes to "gr" → Search continues
User deletes to "g" → Search clears (< 2 chars)
```

## Performance Considerations

- **Memory:** Minimal - just Instant timestamp
- **CPU:** Single timer check per poll cycle (~negligible)
- **Search latency:** Existing search methods unchanged, just triggered more often
- **UI updates:** Same frequency as before (250ms poll interval)

## Risk Mitigation

| Risk | Mitigation |
|------|-----------|
| Search triggers too frequently | Debounce timer prevents excessive calls |
| Auto-search interferes with typing | Only triggers after pause, not on keypress |
| Wrong search triggered | Context-aware dispatch logic |
| Performance degrades | Timer check is O(1), no new queries |
| User confused by auto-appearing results | Intuitive - expected by modern UIs |

## Success Criteria

✅ All 47 existing tests still pass (100%)
✅ 7 new tests for auto-search added (100% passing)
✅ Auto-search triggers on 300ms pause
✅ Search context correctly determined by modal type
✅ Minimum 2-char length requirement respected
✅ No performance degradation (same 250ms poll interval)
✅ Code formatted with rustfmt
✅ Linted with clippy (no new warnings)

## Next Phases

### Phase 3.8: Data Export
- Export filtered records to CSV/JSON
- Include categories and splits
- Timestamped exports

### Phase 4: Advanced Features
- Data import from CSV
- Multi-currency support
- Recurring transactions
- Advanced split tracking

## References

- **STATUS.md** - Overall project status
- **PHASE_3_4_SEARCH_INTEGRATION.md** - Current search implementation
- **PHASE_3_6_SUMMARY.md** - Dashboard implementation reference

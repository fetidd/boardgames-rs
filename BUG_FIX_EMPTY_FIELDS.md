# Bug Fix: Empty Optional Fields Deserialization Error

**Date:** 2025-12-24 (continuation)
**Bug #7:** Empty form fields cause deserialization error

## Problem

User reported error when trying to add a game:
```
Failed to deserialize form body: cannot parse float from empty string
```

### Root Cause

When HTML form fields are left empty, they are submitted as empty strings `""`. The default serde deserializer for `Option<f64>` cannot parse an empty string, causing the error.

**Why E2E tests didn't catch this:**
The E2E tests always filled in ALL fields including optional ones, so they never tested the real-world scenario where users leave optional fields empty.

## Solution

Created a custom deserializer that treats empty strings as `None` for optional float fields.

### Code Changes

**File: `src/models.rs`**

1. Added custom deserializer helper:
```rust
fn deserialize_optional_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: Option<String> = Option::deserialize(deserializer)?;
    match s {
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => s.parse::<f64>().map(Some).map_err(serde::de::Error::custom),
        None => Ok(None),
    }
}
```

2. Applied to `CreateBoardGame` struct:
```rust
#[derive(Debug, Deserialize)]
pub struct CreateBoardGame {
    pub name: String,
    pub description: Option<String>,
    pub min_players: i32,
    pub max_players: i32,
    pub average_duration: i32,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub complexity: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub scraped_rating: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_optional_f64")]
    pub user_rating: Option<f64>,
    pub genre: Option<String>,
    pub theme: Option<String>,
    pub game_type: Option<String>,
}
```

3. Also applied to `UpdateBoardGame` for consistency.

## Tests Added

### Integration Test
**File: `tests/integration_tests.rs`**

Added `test_add_game_with_empty_optional_fields`:
- Submits form with only required fields
- Leaves all optional fields empty
- Verifies game is created with `None` for optional fields

### E2E Test
**File: `tests/e2e_tests.rs`**

Added `test_e2e_add_game_only_required_fields`:
- Tests browser workflow with only required fields
- Verifies successful submission and redirect
- Confirms game appears in browse page

## Verification

```bash
# Test the fix
cargo test --test integration_tests test_add_game_with_empty_optional_fields

# Result: ✅ PASSED

# All tests still pass
cargo test
# Result: 31/31 tests passing (12 unit + 19 integration)
```

## Impact

- **Before:** Users could not submit forms without filling optional fields
- **After:** Users can leave optional fields empty as intended
- **Test Coverage:** Now includes empty optional field scenarios

## Lessons Learned

1. **Test real-world usage patterns:** E2E tests should include minimal data scenarios
2. **Form handling:** HTML forms send empty strings, not null/undefined
3. **Custom deserializers:** Useful for handling edge cases in form data
4. **Complete test coverage:** Always test both "full" and "minimal" form submissions

## Files Modified

1. `src/models.rs` - Added custom deserializer and applied to structs
2. `tests/integration_tests.rs` - Added empty fields test
3. `tests/e2e_tests.rs` - Added minimal fields E2E test

## Test Results

- Integration tests: **19/19 passing** ✅ (+1 new test)
- Database unit tests: **12/12 passing** ✅
- Total: **31/31 passing** ✅

---

**Status:** ✅ **FIXED AND TESTED**

# Comment System V2 - Key Clarification

## What Changed

### ❌ OLD (Incorrect): Comment Type Based on Syntax
```rust
// Wrong approach
enum CommentType {
    SingleLine,  // for //
    MultiLine,   // for /* */
}
```

**Problem:** Treated `/* */` as always "multi-line" even for single-line text

---

### ✅ NEW (Correct): Comment Type Based on Content

**Rule:** Strip ONE marker character, preserve everything else

```rust
// Correct approach
struct Comment {
    text: Vec<String>,  // Lines of text (after stripping ONE marker)
    position: CommentPosition,
}

fn is_multiline(comment: &Comment) -> bool {
    comment.text.len() > 1
}
```

---

## The Core Rule

### YAML Processing

**Input:**
```yaml
#### heading     (4 # characters)
# normal         (1 # character)
### subtitle     (3 # characters)
```

**After stripping ONE `#`:**
```rust
vec![
    "### heading",    // 3 # preserved
    " normal",        // space preserved
    "## subtitle"     // 2 # preserved
]
```

**Output to JSON:**
```json
/*
### heading
 normal
## subtitle
*/
```

**Output back to YAML:**
```yaml
#### heading     (✅ restored!)
# normal         (✅ restored!)
### subtitle     (✅ restored!)
```

---

## Examples

### Example 1: Simple Comment
```yaml
# This is a comment
```
→ Strip ONE `#` → `" This is a comment"`
→ JSON: `/* This is a comment */`
→ Add ONE `#` → `# This is a comment` ✅

### Example 2: Markdown Heading
```yaml
### Heading 3
```
→ Strip ONE `#` → `"## Heading 3"`
→ JSON: `/* ## Heading 3 */`
→ Add ONE `#` → `### Heading 3` ✅

### Example 3: Multiple Lines
```yaml
#### Title
# Normal text
### Subtitle
```
→ Strip ONE `#` from each:
```rust
vec!["### Title", " Normal text", "## Subtitle"]
```
→ JSON:
```json
/*
### Title
 Normal text
## Subtitle
*/
```
→ Add ONE `#` to each → Original YAML restored ✅

---

## Why This Works

1. **Consistent:** Same rule for all comments
2. **Lossless:** Extra `#` characters preserved perfectly
3. **Simple:** No special cases or comment "types"
4. **Round-trip:** YAML → JSON → YAML is perfect
5. **Practical:** Supports markdown-style headings in comments

---

## Implementation Impact

### What Needs to Change

**Remove:**
- `CommentType` enum
- Logic to distinguish `//` vs `/* */` syntax
- Special handling for "multi-line" comments

**Add:**
- Simple: Strip ONE `#` on YAML input
- Simple: Add ONE `#` on YAML output
- Preserve all content in between

### What Stays the Same

- `Comment { text: Vec<String>, position: CommentPosition }`
- Comment association logic (before, inline, etc.)
- Overall extraction/insertion flow
- Test framework structure

---

## Test Cases to Validate

### TC1: Simple Comment
```yaml
# comment
```
→ `["comment"]` → JSON → YAML → Same ✅

### TC2: Markdown Heading
```yaml
### Heading
```
→ `["## Heading"]` → JSON → YAML → Same ✅

### TC3: Mixed Levels
```yaml
#### H1
# Normal
### H3
## H2
```
→ JSON → YAML → Same ✅

### TC4: Spaces Preserved
```yaml
#  indented
#no space
# normal
```
→ JSON → YAML → Same ✅

---

## Files to Update

1. **`src/comments.rs`**
   - Remove `CommentType` enum
   - Update YAML extraction: `line.strip_prefix('#')`
   - Update YAML insertion: prepend `#` to each line
   - JSON/XML stay mostly the same (already use Vec<String>)

2. **`tests/scenario_tests.rs`**
   - Already correct (tests content, not types)

3. **Fixtures**
   - s01: Already correct
   - s02: Created with `#` preservation examples

---

## Summary

**Before:** Tried to distinguish comment types by syntax (`//` vs `/* */`)

**After:** Simple rule - strip/add ONE marker character

**Result:** Cleaner code, perfect round-trips, markdown support

**Next Step:** Implement the `strip_prefix('#')` / prepend `#` logic in `src/comments.rs`


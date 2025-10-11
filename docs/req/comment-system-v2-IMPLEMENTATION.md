# Comment System V2 - Implementation Guide

## Core Algorithm

### Rule: Strip ONE marker, preserve rest

**YAML → Internal:**
```
#### heading     →  "### heading"
# normal         →  "normal"
### subheading   →  "## subheading"
```

**Internal → YAML:**
```
"### heading"     →  #### heading
"normal"          →  # normal
"## subheading"   →  ### subheading
```

**Internal → JSON:**
```
["### heading", "normal", "## subheading"]  →  /*
                                                ### heading
                                                normal
                                                ## subheading
                                                */
```

---

## Comment Structure

```rust
pub struct Comment {
    pub text: Vec<String>,           // Each line of comment text
    pub position: CommentPosition,    // Where comment appears
}

pub enum CommentPosition {
    Before,      // Before the element (on separate line)
    EndOfLine,   // After value, same line
    AfterOpen,   // After { or [, same line
    BeforeClose, // Before } or ], same line
}
```

**Key insight:** No need for `CommentType` enum!
- Single-line: `text.len() == 1`
- Multi-line: `text.len() > 1`

---

## Extraction Logic

### From YAML:
```rust
fn extract_yaml_comment(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix('#') {
        // Strip ONE # (the marker)
        // Keep everything else, including additional # chars
        Some(rest.to_string())
    } else {
        None
    }
}
```

**Example:**
```yaml
#### Title      → extract_yaml_comment → Some("### Title")
# Normal        → extract_yaml_comment → Some(" Normal")
### Subtitle    → extract_yaml_comment → Some("## Subtitle")
```

### From JSON:
```rust
fn extract_json_comment(text: &str) -> Vec<String> {
    // Remove /* and */
    let text = text.trim_start_matches("/*")
                   .trim_end_matches("*/");
    
    // Split into lines
    text.lines()
        .map(|line| {
            // Trim whitespace and optional leading *
            line.trim()
                .trim_start_matches('*')
                .trim()
                .to_string()
        })
        .collect()
}
```

**Example:**
```json
/*
### Title
Normal
## Subtitle
*/
```
→ `vec!["### Title", "Normal", "## Subtitle"]`

### From XML:
Same as JSON but strip `<!--` and `-->`

---

## Insertion Logic

### To YAML:
```rust
fn insert_yaml_comment(comment: &Comment, indent: usize) -> String {
    let mut result = String::new();
    for line in &comment.text {
        result.push_str(&" ".repeat(indent));
        result.push('#');                    // Add ONE #
        if !line.is_empty() {
            result.push(' ');                // Space after #
            result.push_str(line);           // Preserve all content including # chars
        }
        result.push('\n');
    }
    result
}
```

**Example:**
```rust
Comment { 
    text: vec!["### Title", "Normal", "## Subtitle"],
    position: Before 
}
```
→
```yaml
#### Title
# Normal
### Subtitle
```

### To JSON:
```rust
fn insert_json_comment(comment: &Comment, indent: usize) -> String {
    let mut result = String::new();
    result.push_str(&" ".repeat(indent));
    
    if comment.text.len() == 1 {
        // Single line: /* text */
        result.push_str("/* ");
        result.push_str(&comment.text[0]);
        result.push_str(" */");
    } else {
        // Multi-line
        result.push_str("/*\n");
        for line in &comment.text {
            result.push_str(&" ".repeat(indent));
            result.push_str(line);          // Preserve all content
            result.push('\n');
        }
        result.push_str(&" ".repeat(indent));
        result.push_str("*/");
    }
    result
}
```

**Example:**
```rust
Comment { 
    text: vec!["### Title", "Normal", "## Subtitle"],
    position: Before 
}
```
→
```json
/*
### Title
Normal
## Subtitle
*/
```

### To XML:
Same as JSON but use `<!--` and `-->`

---

## Test Cases

### Test 1: Simple Round-Trip
```yaml
# comment
key: value
```
→ JSON →
```json
{
  /* comment */
  "key": "value"
}
```
→ YAML →
```yaml
# comment
key: value
```
✅ Perfect

### Test 2: Preserved # Characters
```yaml
#### heading
# normal
### subtitle
```
→ JSON →
```json
{
  /*
  ### heading
  normal
  ## subtitle
  */
  "key": "value"
}
```
→ YAML →
```yaml
#### heading
# normal
### subtitle
```
✅ Perfect

### Test 3: Single vs Multi-Line Detection
```rust
// Single line
Comment { text: vec!["comment"], position: Before }
→ JSON: /* comment */
→ YAML: # comment

// Multi-line
Comment { text: vec!["line1", "line2"], position: Before }
→ JSON: /*\nline1\nline2\n*/
→ YAML: # line1\n# line2
```

---

## Implementation Steps

### Step 1: Update Comment Structure
- Remove `CommentType` enum
- Keep `Comment { text: Vec<String>, position: CommentPosition }`
- Determine single/multi by `text.len()`

### Step 2: Update Extraction
- YAML: Strip ONE `#`, keep rest
- JSON: Parse `/* */`, split into lines
- XML: Parse `<!-- -->`, split into lines
- All stored as `Vec<String>`

### Step 3: Update Insertion
- YAML: Add ONE `#` per line
- JSON: Wrap in `/* */`, preserve content
- XML: Wrap in `<!-- -->`, preserve content

### Step 4: Test Each Scenario
- s01: Simple before-key comments
- s02: Multi-line with preserved `#` chars
- s03: End-of-line comments
- ... continue through s09

---

## Success Criteria

✅ Simple comments work (s01)
✅ Multi-line comments work (s02)
✅ Extra `#` characters preserved
✅ Round-trip perfect for YAML ↔ JSON
✅ Round-trip perfect for YAML ↔ XML
✅ Round-trip perfect for JSON ↔ XML
✅ All 81 tests passing

---

## Current Status

- [x] Design clarified
- [x] Algorithm documented
- [x] s01 fixtures created
- [x] s02 fixtures created (with # preservation)
- [ ] Implementation updated
- [ ] Tests passing

**Next:** Update `src/comments.rs` to implement this algorithm


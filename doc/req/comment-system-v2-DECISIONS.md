# Comment System V2 - Design Decisions

## Decision Log

### D1: Input Comment Syntax Handling ✅
**Decision:** Option A - Parse both `//` and `/* */` from input, always output as `/* */` in JSON

**Rationale:**
- Accepts common JSON5 syntax
- Simplifies output format
- Single output format easier to generate and test

**Implementation:**
- JSON input: Parse both `//` and `/* */`
- JSON output: Always use `/* */`
- YAML input: Parse `#`
- YAML output: Always use `#`
- XML input: Parse `<!-- -->`
- XML output: Always use `<!-- -->`

---

### D2: Comment Format Mapping ✅
**Decision:** Simple, consistent mapping between formats

**Core Rules:**

1. **YAML to JSON/XML:**
   - Strip ONE `#` from the start of each line
   - Preserve any additional `#` characters as content
   - Multiple consecutive `#` lines → single multi-line block

2. **JSON/XML to YAML:**
   - Add ONE `#` to the start of each line
   - Preserve any `#` characters from the comment text
   - Multi-line blocks → multiple `#` lines

**Examples:**

**Simple comment:**
```yaml
# comment
```
↔
```json
/* comment */
```

**Multi-line comment:**
```yaml
# line 1
# line 2
# line 3
```
↔
```json
/*
line 1
line 2
line 3
*/
```

**Preserved # characters:**
```yaml
#### heading
# normal
### subheading
```
↔
```json
/*
### heading
normal
## subheading
*/
```

**Position Terminology:**
1. **`end-of-line`**: Comment after value, same line
2. **`after-open`**: Comment after `{` or `[`, same line
3. **`before-close`**: Comment before `}` or `]`, same line

**Between Elements:**
Track which element the comment precedes for proper association

---

### D3: Comment Text Processing ✅
**Decision:** Minimal normalization - preserve content, process markers

**Processing Rules:**

1. **YAML Input (`#` comments):**
   - Trim leading/trailing whitespace from line
   - Strip ONE `#` from the start (the comment marker)
   - Preserve remaining `#` characters as content
   - Store as comment text

2. **JSON/XML Input (`/* */` or `<!-- -->`):**
   - Remove opening `/*` or `<!--`
   - Remove closing `*/` or `-->`
   - Trim leading/trailing whitespace from each line
   - Strip decorative `*` if present (optional)
   - Store each line as comment text

3. **Output Formatting:**
   - JSON: Wrap in `/* */` with 2-space indent
   - YAML: Add ONE `#` to start of each line
   - XML: Wrap in `<!-- -->` with proper indent

**Example:**
```yaml
#### Heading
# Normal text
### Subheading
```

**Stored internally as:**
```rust
vec!["### Heading", "Normal text", "## Subheading"]
```

**Output to JSON:**
```json
/*
### Heading
Normal text
## Subheading
*/
```

**Round-trip back to YAML:**
```yaml
#### Heading
# Normal text
### Subheading
```
✅ Preserved perfectly!

---

### D4: XML Type Attributes ✅
**Decision:** Type attributes (`type="str"`, `type="num"`, etc.) are independent of comments

**Rationale:**
- Type attributes exist for JSON/YAML ↔ XML type preservation
- Comments don't affect type information
- Keep type attributes in all XML fixtures/outputs

**Example:**
```xml
<!-- User configuration -->
<user type="str">alice</user>
<!-- Port number -->
<port type="num">8080</port>
```

Both the comment and type attribute are preserved independently.

---

### D5: Input Examples for All Scenarios ✅
**Decision:** Create YAML and XML input versions for each scenario

**Structure per scenario:**
```
scenarios/
  s01-before-key.json   ← JSON input
  s01-before-key.yaml   ← YAML input  
  s01-before-key.xml    ← XML input
  s01-before-key_j2j.json  ← JSON→JSON expected output
  s01-before-key_j2y.yaml  ← JSON→YAML expected output
  s01-before-key_j2x.xml   ← JSON→XML expected output
  s01-before-key_y2j.json  ← YAML→JSON expected output
  ... (9 files per scenario)
```

**Benefits:**
- Makes expectations concrete
- Reveals edge cases early
- Validates round-trip behavior
- Comprehensive test coverage

---

### D6: Array Comment Edge Cases ✅
**Decision:** Preserve comments relative to array element positions

**Supported positions:**
```json
{
  "items": [
    /* before first */
    "first",
    /* between elements */
    "second",
    /* after last (before-close) */
  ]
}
```

**Key principle:** Position relative to elements matters, exact line position is best-effort.

**Output example (YAML):**
```yaml
items:
  # before first
  - first
  # between elements
  - second
  # after last
```

---

## Implementation Priority

### Phase 1: Core Scenarios (s01-s05)
1. `s01-before-key` - Comment before object property
2. `s02-multiline` - Multi-line comment block
3. `s03-end-of-line` - Comment after value
4. `s04-after-open` - Comment after `{` or `[`
5. `s05-inside-object` - Comment as first line in object

### Phase 2: Complex Scenarios (s06-s09)
6. `s06-before-close` - Comment before `}` or `]`
7. `s07-between-array` - Comment between array elements
8. `s08-multiple` - Multiple consecutive comments
9. `s09-head-file` - Comment before opening `{`

### Phase 3: Edge Cases (s10+)
10. `s10-array-edges` - Before first, after last array elements
11. `s11-empty-structures` - Comments with empty `{}` or `[]`
12. `s12-nested-deep` - Multi-level nested comments

---

## Comment Association Algorithm

### Rule Priority (Highest to Lowest):

1. **Same Line (Inline)**
   - If comment is on same line as code element
   - Position: `end-of-line`, `after-open`, or `before-close`

2. **Within Distance (Before Element)**
   - If comment is within 5 lines before a key/element
   - No other key/element in between
   - Attach as "before" comment

3. **Orphaned (Best Effort)**
   - Comment with no clear association
   - Attach to nearest element or structure
   - May be dropped in extreme cases

### Distance Calculation:
- Count actual line numbers
- Example: Comment on line 10, key on line 14 = 4 lines apart (within threshold)
- Blank lines and closing braces count toward distance

---

## Output Formatting Rules

### JSON Output (with comments):
```json
{
  /* Before-key comment */
  "key": "value",
  "inline": "value" /* end-of-line comment */
}
```

**Rules:**
- 2-space indentation
- Comments inherit indentation of following element
- One blank line between major sections (optional)
- Always use `/* */` format

### YAML Output (with comments):
```yaml
# Before-key comment
key: value
inline: value  # end-of-line comment (2 spaces before #)
```

**Rules:**
- Standard YAML indentation (2 spaces)
- `#` for all comments
- 2 spaces before inline `#` comments

### XML Output (with comments):
```xml
<!-- Before-element comment -->
<key type="str">value</key>
<inline type="str">value</inline> <!-- end-of-line comment -->
```

**Rules:**
- 2-space indentation
- `<!-- -->` for all comments
- Type attributes always present
- Comments at same indent level as element

---

## Success Criteria

✅ Decisions documented and approved
✅ All 9 fixtures per scenario (3 inputs × 3 outputs)
✅ Comment positions preserved relative to elements
✅ Whitespace normalized consistently
✅ Round-trip preserves data and best-effort comments
✅ Clear error messages for edge cases

---

## Future Considerations

### Sorting with Comments
If element sorting is implemented:
- **Preserve comments with their elements**
- **Warning:** "Comments repositioned due to sorting"
- **Rule:** Comment travels with its associated element

### Performance
- Comment extraction/insertion should be < 10% overhead
- Minify mode skips comment processing entirely
- Large files (>10MB) may need streaming approach

### Compatibility
- V1 fixtures should still work (best-effort)
- Migration guide for users with existing comments
- Deprecation timeline for old format (if needed)


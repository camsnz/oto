# Comment System V2 - Requirements Review

## ✅ What's Clear and Good

1. **Core principles** are well-defined
2. **CLI flags** are clear and sensible
3. **9 scenarios** provide good coverage
4. **Test matrix structure** is solid
5. **Best-effort approach** is pragmatic

---

## ❓ Questions & Ambiguities

### Q1: JSON Comment Syntax - Input Handling
**Issue:** Doc says "Always use `/* */` format" but doesn't clarify INPUT handling.

**Questions:**
- If input JSON has `// comments`, do we:
  - a) Parse and convert to `/* */`? ✓ (Recommended)
  - b) Ignore them?
  - c) Error out?

**Recommendation:** Parse both `//` and `/* */` from input, always output as `/* */`

---

### Q2: What is "Inline"?
**Issue:** "Inline" is used for different positions:
- Scenario 3: `"port": 8080 /* after value */`
- Scenario 4: `"server": { /* after opening brace */`

**Questions:**
- Are these both "inline" or different categories?
- Should we distinguish:
  - "end-of-line" (after value, before comma/newline)
  - "inline-structure" (after `{` or `[`)
  - "trailing" (after last element, before closing)

**Recommendation:** Define 3 subcategories:
1. **end-of-line**: After value, same line
2. **after-open**: After `{` or `[`, same line  
3. **before-close**: Before `}` or `]`, same line

---

### Q3: Multi-Line Formatting
**Issue:** Scenario 2 shows leading spaces in JSON input but stripped in output.

**Input:**
```json
/*
 This has leading space
 on each line
 */
```

**Questions:**
- Do we preserve leading whitespace in comment text?
- Do we strip leading `*` characters?
- Do we normalize indentation?

**Recommendation:** Strip leading whitespace and `*` from each line, output clean text

---

### Q4: Missing Input Format Examples
**Issue:** All scenario inputs are JSON. YAML and XML inputs are missing.

**Example - Scenario 1 needs:**
```yaml
# YAML Input
# User configuration
user: alice
```

```xml
<!-- XML Input -->
<root>
  <!-- User configuration -->
  <user>alice</user>
</root>
```

**Recommendation:** Add YAML and XML input examples for each scenario

---

### Q5: Trailing Commas in JSON
**Issue:** Scenario 6 shows:
```json
{
  "settings": {
    "debug": true    // ← No comma
    /* end of settings */
  }
}
```

This is only valid if `debug` is the last property.

**Questions:**
- Is this intentional?
- Should we show both cases (with/without trailing property)?

**Recommendation:** Clarify that comments after last property are a special case

---

### Q6: Array Comment Positions
**Issue:** Scenario 7 only shows comment BETWEEN elements.

**Missing cases:**
- Before first element: `[ /* comment */ "first", ... ]`
- After last element: `[ ..., "last" /* comment */ ]`
- Inside array object: `[ { /* comment */ "key": "val" } ]`

**Recommendation:** Add sub-scenarios or separate scenario for these

---

### Q7: XML Type Attributes
**Issue:** Some XML examples have `type="str"`, others don't.

**Scenario 1 fixture has:**
```xml
<user type="str">alice</user>
```

But requirements doc shows:
```xml
<user>alice</user>
```

**Questions:**
- Should comments affect whether type attributes are included?
- Should type attributes always be present?
- Is this a fixture error?

**Recommendation:** Clarify type attribute policy in requirements

---

### Q8: Empty Structures with Comments
**Issue:** Missing scenario for empty objects/arrays.

**Example:**
```json
{
  /* No properties yet */
  "config": {}
}
```

**Recommendation:** Add as scenario or note as edge case

---

### Q9: Nested Comments
**Issue:** No scenario showing comments at multiple nesting levels.

**Example:**
```json
{
  /* Top level */
  "server": {
    /* Nested level */
    "host": "localhost"
  }
}
```

**Recommendation:** Add scenario or clarify that existing scenarios cover this

---

### Q10: Comment Association Distance
**Issue:** Doc says "within 3 blank lines" but doesn't define "blank line".

**Questions:**
- Does a line with only whitespace count as blank?
- Does a line with only `}` count as blank?
- Is "3 blank lines" = 4 total lines (comment + 3 blank + key)?

**Recommendation:** Use specific line count (e.g., "within 5 lines total")

---

## 🚨 Inconsistencies

### I1: Test Matrix Math
**Doc says:** "9 formats x 9 scenarios = 81 tests"

**Should say:** "3 source formats × 3 destination formats × 9 scenarios = 81 tests"

---

### I2: Scenario Numbering
**Current:** s01 through s09 (9 scenarios)

**But missing:**
- Array edge cases (before first, after last)
- Empty structures
- Deeply nested comments

**Recommendation:** Either:
- Add more scenarios (s10, s11, ...)
- Or document as variations within existing scenarios

---

### I3: Default Behavior Statement
**Line 252:** "Output with `--pretty` (default)"

**But:** We removed `--pretty` flag, it's now always default

**Fix:** Change to "Output is pretty-printed by default (2-space indent)"

---

## 💡 Recommended Scenario Additions

### S10: Comment Before Array Opening
```json
{
  /* List of items */
  "items": [
    "first"
  ]
}
```

### S11: Empty Structure with Comment
```json
{
  /* TODO: Add config */
  "config": {}
}
```

### S12: Nested Multi-Level Comments
```json
{
  /* Database config */
  "database": {
    /* Primary server */
    "primary": {
      /* Connection string */
      "host": "db1.local"
    }
  }
}
```

---

## 📋 Recommended Next Steps

### 1. Clarify Ambiguities (This Document)
- [ ] Q1: Input comment syntax handling
- [ ] Q2: Define "inline" subcategories  
- [ ] Q3: Multi-line whitespace rules
- [ ] Q7: XML type attribute policy
- [ ] Q10: Comment association distance

### 2. Add Missing Examples
- [ ] Q4: YAML and XML input examples for each scenario
- [ ] Q6: Complete array comment positions

### 3. Fix Inconsistencies
- [ ] I1: Correct test matrix math explanation
- [ ] I3: Remove outdated `--pretty` references

### 4. Expand Scenarios (Optional)
- [ ] S10: Before array opening
- [ ] S11: Empty structures
- [ ] S12: Nested multi-level

### 5. Create Decision Document
Once questions are answered, create:
`comment-system-v2-DECISIONS.md` documenting all design choices

---

## 🎯 Priority Order

**HIGH (Must resolve before implementation):**
- Q1: Input comment handling
- Q2: Define "inline" clearly
- Q3: Multi-line formatting rules
- Q7: XML type attributes

**MEDIUM (Should resolve for completeness):**
- Q4: Add YAML/XML input examples
- Q6: Array edge cases
- I1, I3: Fix documentation inconsistencies

**LOW (Can defer or mark as future work):**
- Q8, Q9: Additional scenarios
- S10-S12: Scenario expansions

---

## ✅ Action Items

1. **Review this document** - Identify any additional issues
2. **Answer questions** - Make concrete decisions on ambiguities
3. **Update requirements** - Incorporate decisions and fixes
4. **Create decision log** - Document why each choice was made
5. **Begin implementation** - Start with simplest scenario (s01)


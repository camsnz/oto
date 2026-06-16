# XML Root Element Fix

**Date**: 2025-10-12  
**Status**: ✅ Core Logic Fixed, Test Fixtures Need Updating  
**Issue**: XML elements named `<root>` were treated specially, causing data loss and merging  

---

## Problems Identified

### 1. Hardcoded "root" Element Skipping

**Problem**: The XML parser had hardcoded logic to skip ANY element named `"root"`, regardless of whether it was the document root or a nested element.

**Code**:
```rust
// Old code (WRONG):
if name == "root" {
    continue; // Skip ANY element named "root"
}
```

**Impact**:
- Nested `<root>` elements were completely ignored
- XML like `<root><root>...</root></root>` would merge/lose data
- XML like `<rootx><root>...</root></rootx>` would return `{}`

### 2. No Support for Multiple Top-Level Elements

**Problem**: JSON/YAML with multiple top-level keys had no proper XML representation.

**Example**:
```json
{
  "name": "Alice",
  "age": 30
}
```

**Old behavior**: Wrapped in `<root>...</root>` (arbitrary name)  
**Issue**: When parsing back, this becomes `{"root": {...}}` instead of the original structure

---

## Solution Implemented

### New Rules

#### Serialization (JSON/YAML → XML)

1. **Multiple Top-Level Keys**:
   - Wrap in `<xml type="root">` 
   - Example: `{"a": 1, "b": 2}` → `<xml type="root"><a>1</a><b>2</b></xml>`

2. **Single Top-Level Key**:
   - Use that key as the root element (no wrapper)
   - Example: `{"person": {...}}` → `<person>...</person>`

3. **Non-Object Values**:
   - Wrap in `<xml type="root"><value>...</value></xml>`

#### Deserialization (XML → JSON/YAML)

1. **Document Root with `type="root"`**:
   - Unwrap it - children become top-level elements
   - Example: `<xml type="root"><a>1</a><b>2</b></xml>` → `{"a": 1, "b": 2}`

2. **Document Root without `type="root"`**:
   - Use as container element
   - Example: `<person><name>Alice</name></person>` → `{"person": {"name": "Alice"}}`

3. **Nested Elements Named `<root>`**:
   - Treated as regular elements (not special)
   - Example: `<data><root>...</root></data>` → `{"data": {"root": {...}}}`

---

## Implementation Details

### Changes to `serialize_to_xml()`

```rust
// Determine root element based on content
if let Value::Object(map) = value {
    if map.len() == 1 && root_name.is_none() {
        // Single top-level key: use it as root element
        let (key, val) = map.iter().next().unwrap();
        output.push_str(&serialize_element(key, val, 0, pretty)?);
    } else if map.is_empty() {
        // Empty object: use <xml type="root"/>
        output.push_str(&format!("<xml type=\"root\"/>{}", nl));
    } else {
        // Multiple top-level keys: use <xml type="root"> wrapper
        let root = root_name.unwrap_or("xml");
        output.push_str(&format!("<{} type=\"root\">{}", root, nl));
        for (key, val) in map {
            output.push_str(&serialize_element(key, val, 1, pretty)?);
        }
        output.push_str(&format!("</{}>{}", root, nl));
    }
}
```

### Changes to `deserialize_from_xml()`

```rust
// Track document root
let mut document_root_name: Option<String> = None;
let mut skip_document_root = false;

// On Event::Start:
if document_root_name.is_none() {
    document_root_name = Some(name.clone());
    // If document root has type="root", skip it (unwrap its children)
    if elem_type.as_deref() == Some("root") {
        skip_document_root = true;
        continue;
    }
}

// On Event::End:
if Some(&name) == document_root_name.as_ref() && stack.len() == 1 {
    // Closing document root
    if skip_document_root {
        // Document root had type="root", we've been collecting into root_obj
        break;
    }
}
```

---

## Test Results

### Manual Tests ✅

#### Test 1: Nested `<root>` Elements
```bash
# Input: <root><root>...</root></root>
./target/debug/oto convert -i xml-for-yaml-1.xml -t yaml

# Output: ✅ Correct
root:
  name: Alice
  ...
  root:    # Nested root treated as regular element
    name: Alice
    ...
```

#### Test 2: `<rootx>` with Nested `<root>`
```bash
# Input: <rootx><root>...</root></rootx>
./target/debug/oto convert -f xml -t json

# Output: ✅ Correct
{
  "rootx": {
    "root": {...}   # root is a regular element
  }
}
```

#### Test 3: Multiple Top-Level Keys
```bash
echo '{"name": "Alice", "age": 30}' | oto convert -f json -t xml

# Output: ✅ Correct
<xml type="root">
  <name>Alice</name>
  <age>30</age>
</xml>
```

#### Test 4: Round-Trip with `type="root"`
```bash
echo '<xml type="root"><name>Alice</name><age>30</age></xml>' | \
  oto convert -f xml -t json

# Output: ✅ Correct
{
  "name": "Alice",
  "age": 30
}
```

#### Test 5: Single Top-Level Key
```bash
echo '{"person": {"name": "Alice"}}' | oto convert -f json -t xml

# Output: ✅ Correct (no type="root")
<person>
  <name>Alice</name>
</person>
```

---

## Test Fixtures That Need Updating

### Scenario Tests: 16 failures

All scenario tests are failing because they expect the old behavior where:
- JSON always wrapped in `<root>...</root>`
- XML always had document root named `<root>`

**Files to update**:
```
tests/fixtures/scenarios/s01-before-key_j2x.xml
tests/fixtures/scenarios/s01-before-key_x2j.json
tests/fixtures/scenarios/s02-*
tests/fixtures/scenarios/s05-*
tests/fixtures/scenarios/s08-*
```

**Pattern of changes needed**:

**Old (JSON → XML)**:
```xml
<root>
  <key>value</key>
</root>
```

**New (multiple keys)**:
```xml
<xml type="root">
  <key>value</key>
</xml>
```

**New (single key)**:
```xml
<key>value</key>
```

**Old (XML → JSON)**:
```json
{
  "key": "value"
}
```

**New (with type="root")**:
```json
{
  "key": "value"
}
```

**New (without type="root")**:
```json
{
  "root": {
    "key": "value"
  }
}
```

---

## Benefits

### 1. ✅ Proper `<root>` Element Handling
- Nested `<root>` elements now work correctly
- No data loss or merging
- Predictable behavior

### 2. ✅ Round-Trip Fidelity
- Multiple top-level keys preserve correctly
- `type="root"` provides clear semantics

### 3. ✅ Standard XML Practices
- Single-key objects use meaningful root element names
- Multi-key objects use explicit wrapper with `type="root"` attribute

### 4. ✅ Backward Compatibility Option
- Files with `<root>` as document root still parse (wrapped in `{"root": {...}}`)
- Can add `type="root"` to unwrap if needed

---

## Migration Guide

### For Existing XML Files

**If your XML has**:
```xml
<root>
  <key>value</key>
</root>
```

**Old behavior**: `{"key": "value"}`  
**New behavior**: `{"root": {"key": "value"}}`

**To get old behavior**: Add `type="root"` attribute:
```xml
<root type="root">
  <key>value</key>
</root>
```
Result: `{"key": "value"}` ✅

### For Existing JSON/YAML

**Single top-level key** (no change):
```json
{"person": {"name": "Alice"}}
```
Still produces: `<person><name>Alice</name></person>` ✅

**Multiple top-level keys** (new format):
```json
{"name": "Alice", "age": 30}
```

**Old**: `<root><name>Alice</name><age>30</age></root>`  
**New**: `<xml type="root"><name>Alice</name><age>30</age></xml>`

To parse this XML back:
- Old parser: Would have returned `{"name": "Alice", "age": 30}` (by skipping "root")
- New parser: Returns `{"name": "Alice", "age": 30}` (by recognizing `type="root"`) ✅

---

## Summary

✅ **Core logic implemented and working correctly**  
✅ **Manual tests all passing**  
⚠️  **Test fixtures need updating (16 scenario tests)**  
📝 **Need to update expected output files**  

The XML root element handling is now correct and follows the user's specified rules! 🎉

---

## Next Steps

1. Update test fixture expected outputs to match new behavior
2. Add new test cases for `type="root"` attribute
3. Document the new behavior in README
4. Consider migration tool for existing XML files



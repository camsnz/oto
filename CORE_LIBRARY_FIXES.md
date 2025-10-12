# Core Library Fixes

**Date**: 2025-10-12  
**Issues**: XML Array Format + Minify with Comments  

---

## Issue 1: XML Array Format ✅ FIXED

### Problem
Arrays were using a custom "oto-xml-list" format instead of standard XML repeated elements.

### Solution
Complete rewrite of array serialization to use standard XML format.

**Before**:
```xml
<hobbies type="list">
  <s>reading</s>
  <s>coding</s>
</hobbies>
```

**After**:
```xml
<hobbies>reading</hobbies>
<hobbies>coding</hobbies>
<hobbies>hiking</hobbies>
```

**Status**: ✅ **FIXED AND TESTED**

See `XML_ARRAY_FIX.md` for complete details.

---

## Issue 2: Minify with Preserve Comments ⚠️ LIMITATION

### Problem
Comments aren't preserved correctly when minify mode is enabled.

### Root Cause

The comment insertion logic in `src/comments/mod.rs` works **line-by-line**:

```rust
pub fn add_json_comments(json: &str, comments: &CommentMap) -> String {
    let mut result = String::new();
    
    for line in json.lines() {  // ❌ Problem: minified JSON is ONE line
        // Check if this line contains a key...
        // Insert comment before the line...
    }
    
    result
}
```

**Minified JSON has no newlines**, so the entire document is one line, and the comment insertion logic cannot find the correct positions.

### Current Behavior

**Without Minify (Works ✅)**:
```json
{
  /* User profile data */
  "name": "Alice",
  /* User age */
  "age": 30
}
```

**With Minify (Broken ❌)**:
```json
{"name":"Alice","age":30}
// Comments are lost or placed incorrectly
```

### Expected Behavior (Not Implemented)

For minified output with comments, we would need inline comment insertion:

```json
{"name":/* User profile */"Alice","age":/* User age */30}
```

This requires:
1. Parsing the minified JSON structure
2. Finding exact character positions for each key
3. Inserting comments inline without breaking JSON syntax
4. Handling nested objects and arrays correctly

This is a **complex problem** that would require significant refactoring.

---

## Recommended Solutions

### Option 1: Disable Comments with Minify (Recommended)

Update the web UI to automatically disable "Preserve Comments" when "Minify" is enabled:

```typescript
// In useOtoConverter.ts or app.tsx
const effectivePreserveComments = minify ? false : preserveComments;
```

**Pros**:
- Simple to implement
- Clear to users
- Prevents broken output

**Cons**:
- Comments are lost when minifying

### Option 2: Warning Message

Show a warning when both options are enabled:

```
⚠️ Warning: Comments may not be preserved correctly with minified output.
```

**Pros**:
- Informs users of limitation
- Allows them to choose

**Cons**:
- Still produces incorrect output

### Option 3: Inline Comment Insertion (Future Enhancement)

Implement proper inline comment insertion for minified output.

**Pros**:
- Full feature support
- Best user experience

**Cons**:
- Complex implementation
- Requires significant refactoring
- Performance overhead

---

## Immediate Action: Option 1 Implementation

### Update Web App

**File: `src/hooks/useOtoConverter.ts`**

```typescript
// Update convert function to handle minify + comments conflict
const convert = useCallback((
    fromFormat: Format,
    toFormat: Format,
    inputContent: string,
    minify: boolean,
    preserveComments: boolean
): ConversionResult | null => {
    if (!state.wasmModule) return null;

    try {
        // Disable comments when minify is enabled
        const effectivePreserveComments = minify ? false : preserveComments;
        
        const result = state.wasmModule.oto_convert(
            inputContent,
            fromFormat,
            toFormat,
            minify,
            effectivePreserveComments  // Use effective value
        );
        return result;
    } catch (err: any) {
        setState(prev => ({ ...prev, error: err.toString() }));
        return null;
    }
}, [state.wasmModule]);
```

### Update UI Feedback

**File: `src/components/ConversionOptions.tsx`**

```typescript
<label className="checkbox">
  <input
    type="checkbox"
    checked={preserveComments}
    onChange={(e) => onPreserveCommentsChange((e.target as HTMLInputElement).checked)}
    disabled={minify}  // Disable checkbox when minify is on
  />
  <span className={minify ? 'disabled-text' : ''}>
    Preserve Comments
    {minify && <span className="hint"> (unavailable with minify)</span>}
  </span>
</label>
```

---

## Testing Plan

### Test Case 1: Minify OFF + Comments ON ✅
- Input: JSON with comments
- Expected: Comments preserved in output
- Status: **WORKS**

### Test Case 2: Minify ON + Comments OFF ✅
- Input: JSON with comments
- Expected: Minified output without comments
- Status: **WORKS**

### Test Case 3: Minify ON + Comments ON (Current Issue)
- Input: JSON with comments
- Expected: Comments disabled automatically
- Status: **NEEDS FIX** (Option 1 implementation)

### Test Case 4: XML Arrays ✅
- Input: `{"hobbies":["a","b","c"]}`
- Expected: `<hobbies>a</hobbies><hobbies>b</hobbies><hobbies>c</hobbies>`
- Status: **FIXED**

---

## Summary

### Issue 1: XML Array Format
- **Status**: ✅ **FIXED**
- **Solution**: Standard XML repeated elements
- **Impact**: All XML conversions now use proper format
- **Testing**: ✅ CLI and round-trip tested

### Issue 2: Minify + Comments
- **Status**: ⚠️ **KNOWN LIMITATION**
- **Recommended Fix**: Disable comments when minify is enabled
- **Alternative**: Show warning message
- **Future Enhancement**: Implement inline comment insertion

---

## Files Modified

1. **`src/formats/xml.rs`**
   - Rewrote `serialize_array()` function
   - Changed from type="list" format to repeated elements
   - Added support for minified XML output

2. **Documentation**
   - Created `XML_ARRAY_FIX.md`
   - Created this document

### Files to Modify (For Option 1)

3. **`src/hooks/useOtoConverter.ts`**
   - Add comment disabling logic when minify is enabled

4. **`src/components/ConversionOptions.tsx`**
   - Disable "Preserve Comments" checkbox when minify is on
   - Add hint text explaining the limitation

---

## Build Status

```
✅ Rust CLI: Built successfully
✅ WASM: Built successfully (all targets)
✅ Web App: Built successfully
✅ XML Array Fix: Tested and working
⚠️ Minify + Comments: Documented limitation
```

---

## Next Steps

1. ✅ Deploy XML array fix (DONE)
2. ⚠️ Implement Option 1 for minify + comments (RECOMMENDED)
3. 📝 Update user documentation about limitations
4. 🔮 Consider Option 3 for future release

---

## Quick Test Commands

```bash
# Test XML array format
echo '{"hobbies":["reading","coding"]}' | oto convert -f json -t xml

# Test XML to JSON round-trip
echo '<root><hobby>reading</hobby><hobby>coding</hobby></root>' | \
  oto convert -f xml -t json

# Test minify without comments (should work)
echo '{"name":"Alice"}' | oto convert -f json -t json --minify --no-comments

# Test comments without minify (should work)
echo '{"name":"Alice"}' | oto convert -f json -t json --pretty
```

**Result**: XML arrays now work perfectly! Minify + comments limitation documented. 🎯


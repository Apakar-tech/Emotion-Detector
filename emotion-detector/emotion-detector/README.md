# Emotion Detection Agent

A WebAssembly-powered agent for emotion classification built with Rust.

## Input
```json
"I am thrilled to be here"
```

## Output
JSON object with:
- input: original text
- emotion: result (happy, sad, angry, neutral, etc.)

## Example

Input:
```json
"I am thrilled to be here"
```

Output:
```json
{ "input": "I am thrilled to be here", "emotion": "happy" }
```

## Test Result
Run command:
```
node index.js "I am thrilled to be here"
```

Result:
```json
{ "input": "I am thrilled to be here", "emotion": "happy" }
```


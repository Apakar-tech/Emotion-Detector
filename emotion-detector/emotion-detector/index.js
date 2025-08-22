const { detect_emotion } = require('./agent/pkg/agent');
const input = process.argv[2];
if (!input) {
    console.error("Input required");
    process.exit(1);
}
console.log({ response: detect_emotion(input) });

// Rust module embedded at build time for Electron's main process.
const wasm = new WebAssembly.Instance(new WebAssembly.Module(Buffer.from("WASM_BASE64", "base64"))).exports as {
    memory: WebAssembly.Memory;
    reserve(size: number): number;
    parse(offset: number): number;
    length(): number;
};

export function getThemeInfo(css: string, fileName: string): UserThemeHeader {
    const name = Buffer.from(fileName);
    const input = Buffer.concat([name, Buffer.from(css)]);
    const start = wasm.reserve(input.length);
    new Uint8Array(wasm.memory.buffer, start, input.length).set(input);
    const result = wasm.parse(name.length);
    return JSON.parse(Buffer.from(wasm.memory.buffer, result, wasm.length()).toString());
}

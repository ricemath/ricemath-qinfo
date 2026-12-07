# @ricemath/qinfo

JavaScript wrapper of the ricemath-qinfo WebAssembly module. The package holds the module
(`qinfo.wasm`); the wrapper computes nothing itself.

```sh
npm install @ricemath/qinfo
```

Node 22 or later:

```js
import { load } from "@ricemath/qinfo";

// With no argument, load() reads the qinfo.wasm file of the package.
const m = await load();

// The density matrix of |0>, row-major, real and imaginary part of each entry.
const rho = [1, 0, 0, 0, 0, 0, 0, 0];
console.log(m.f64.purity(2, rho)); // 1
```

`load(bytes)` with the module bytes or a compiled `WebAssembly.Module` also works. In a browser,
`load()` fetches `qinfo.wasm` next to `qinfo.js`.

The functions, the matrix layout and the errors are described in
[docs/wasm.md](https://github.com/ricemath/ricemath-qinfo-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

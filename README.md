# brushes-converter

Desktop app that converts brushes between painting apps.

![Brush Converter with a Procreate brush set loaded](docs/screenshot.png)

| | Reads | Writes |
|---|---|---|
| Procreate | `.brushset`, `.brush` | `.brushset` |
| Photoshop | `.abr` | `.abr` |
| Krita | `.kpp`, `.bundle` | `.bundle` |
| Clip Studio Paint | `.sut` (name and images only) | — |
| PNG folder | — | `tip.png`, `grain.png`, `settings.json` |

Drop a file on the window, uncheck the brushes you don't want, pick the output
format and export. The interface is described in [docs/ui-spec.md](docs/ui-spec.md).

```sh
# run (debug)
cargo run

# run (release)
cargo run --release

# build release binary -> target/release/brushes-converter
cargo build --release

# run tests
cargo test
```

The bundled Fredoka and Nunito fonts are under the SIL Open Font License; see
`assets/fonts`.

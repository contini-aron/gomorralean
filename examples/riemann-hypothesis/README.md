# riemann-hypothesis

Copia dei file `.lean` di
[leanprover-community/riemann-hypothesis](https://github.com/leanprover-community/riemann-hypothesis),
commit `8c828edadfd659acdec2107f13ecf010284f919a`, distribuiti sotto licenza Apache 2.0
(vedi `LICENSE` e `NOTICE`). Gli originali non sono stati modificati.

Accanto a ogni `X.lean` c'è `X.glean`, generato con:

    gomorralean --a-napule X.lean > X.glean

Il test `tests/riemann.rs` verifica che ogni coppia si traduca nei due versi e che il giro
completo (lean -> glean -> lean e glean -> lean -> glean) non cambi nulla.

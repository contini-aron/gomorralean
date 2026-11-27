# GomorraLean

**Lean 4, made uagliò.** A transpiler between [Lean 4](https://lean-lang.org) and
Neapolitan, in the spirit of GomorraSQL:
every Lean keyword, tactic and symbol has its own Neapolitan phrase.

```lean
theorem cantor_no_surjection (α : Type) (f : α → Set α) : ¬ Surj f := by
  intro hf
  let S : Set α := fun x => x ∉ f x
```

becomes

```
giur' 'ncopp' a mammà cantor_no_surjection (α : Robba) (f : α porta a Mucchio α) : nun è overo ca Surj f vo' dicere e mo' vide
  trase hf
  mettimm ca S : Mucchio α vo' dicere chillo ca x addiventa x nun sta 'int'a f x
```

The translation is **bijective**: `.lean -> .glean -> .lean` always gives back the
original file byte for byte, and so does `.glean -> .lean -> .glean`.

## Installation

You need a Rust toolchain (`cargo`). If you don't have one, get it from
[rustup.rs](https://rustup.rs), or on Nix run `nix-shell -p cargo rustc`.

Install straight from GitHub:

```bash
cargo install --git https://github.com/contini-aron/gomorralean
```

Or from a local clone:

```bash
git clone git@github.com:contini-aron/gomorralean.git
cd gomorralean
cargo install --path .
```

Either way the `gomorralean` binary ends up in `~/.cargo/bin`. Make sure that
directory is on your `PATH`.

To build without installing, run `cargo build --release`. The binary is then at
`target/release/gomorralean`.

## Usage

```
gomorralean [--a-napule] <file>
```

The result is printed to stdout, and errors go to stderr with exit code 1.

| Command | Direction |
|---|---|
| `gomorralean file.glean` | Neapolitan to Lean |
| `gomorralean --a-napule file.lean` | Lean to Neapolitan |

### Tutorial

**1. Translate a Lean file to Neapolitan.**

```bash
gomorralean --a-napule examples/cantor.lean > cantor.glean
```

**2. Edit `cantor.glean` in Neapolitan**, then translate it back to Lean:

```bash
gomorralean cantor.glean > Cantor.lean
lake env lean Cantor.lean   # check it as usual
```

**3. Check the round trip.** Both of these print nothing, because the files are identical:

```bash
diff examples/cantor.lean <(gomorralean <(gomorralean --a-napule examples/cantor.lean))
diff examples/cantor.glean <(gomorralean --a-napule <(gomorralean examples/cantor.glean))
```

To check a whole Lean project in one go:

```bash
for f in $(find . -name '*.lean'); do
  gomorralean --a-napule "$f" | gomorralean /dev/stdin | cmp -s - "$f" || echo "DIFF $f"
done
```

## The vocabulary

| Lean | Neapolitan | | Lean | Neapolitan |
|---|---|---|---|---|
| `import` | `fa' venì` | | `Type` | `Robba` |
| `def` | `stabbilimm` | | `Prop` | `Fatto` |
| `theorem` | `giur' 'ncopp' a mammà` | | `Set` | `Mucchio` |
| `lemma` | `giur' 'ncopp' 'a zia` | | `True` | `Overo` |
| `example` | `pe' ffà n'esempio` | | `False` | `Fauzo` |
| `by` | `e mo' vide` | | `:=` | `vo' dicere` |
| `fun` | `chillo ca` | | `=>` | `addiventa` |
| `let` | `mettimm ca` | | `¬` | `nun è overo ca` |
| `have` | `tenimm` | | `∀` | `pe' ogne` |
| `show` | `fa' vedè` | | `∃` | `ce stà` |
| `intro` | `trase` | | `∈` | `sta 'int'a` |
| `obtain` | `acchiappa` | | `∉` | `nun sta 'int'a` |
| `constructor` | `spartimm` | | `↔` | `è 'a stessa cosa 'e` |
| `exact` | `t'o dongo` | | `→` | `porta a` |
| `apply` | `nzipp` | | `∧` | `e pure` |
| `rw` | `cagna` | | `∨` | `o si no` |
| `rwa` | `cagna e chiur` | | | |
| `at` | `ncopp'a` | | | |
| `simp` | `aggiusta tutto` | | | |
| `exfalso` | `è tutto fauzo` | | | |
| `sorry` | `scusate 'o disturbo` | | | |

Anything else, such as identifiers and tactics not in the table, passes through
unchanged. Comments (`--`, `/- -/`) and strings are never touched. Matching respects
word boundaries, so `hat`, `byte` and `h.at` stay as they are, and the longest match
wins, so `rwa` is `cagna e chiur` and not `cagna` + `a`.

The vocabulary lives in `VOCABOLARIO` at the top of `src/lib.rs`.

## Two special characters

Bijectivity needs two marks, which you will see in `.glean` files.

**`‿` (glue).** A symbol stuck to a word gets glue, so the words don't merge and
`¬p` stays distinguishable from `¬ p`:

| Lean | Neapolitan |
|---|---|
| `¬ p` | `nun è overo ca p` |
| `¬p` | `nun è overo ca‿p` |
| `x:=1` | `x‿vo' dicere‿1` |
| `(¬p)` | `(nun è overo ca‿p)` |

**`§` (escape).** A Lean identifier that would read as Neapolitan, such as a variable
called `trase`, is escaped so it doesn't come back as `intro`:

```lean
example (trase : Prop) (p : Prop) (h : ¬p) : True := by
```

```
pe' ffà n'esempio (§trase : Fatto) (p : Fatto) (h : nun è overo ca‿p) : Overo vo' dicere e mo' vide
```

A literal `§` in Lean code is written `§§`. Escapes are added only where they are
needed: across the 805 files of the riemann-hypothesis example, none were needed.

## Errors (`Caggia fà?!`)

A `.glean` file is accepted only if translating it back gives exactly the same file.
Otherwise you get an error that tells you what to write instead.

Raw Lean in a `.glean` file:

```
Caggia fà?! Riga 2: 'theorem' è robba 'e Lean. Cca se parla napulitano: scrive "giur' 'ncopp' a mammà".
```

A non-canonical form, such as two spaces inside a phrase:

```
Caggia fà?! Riga 1: accussì nun se torna arreto.
  scritto: cagna  e chiur [h] ncopp'a x
  scrive:  cagna e chiur [h] ncopp'a x
```

## Examples and tests

- `examples/cantor.lean` and `examples/cantor.glean`: Cantor's theorem, in both languages.
- `examples/riemann-hypothesis/`: the 805 `.lean` files of
  [leanprover-community/riemann-hypothesis](https://github.com/leanprover-community/riemann-hypothesis)
  (Apache 2.0, see the `LICENSE` and `NOTICE` in that folder), each with its `.glean`.

```bash
cargo test
```

This runs the unit tests, two randomized round-trip tests of 50,000 cases each, and
`tests/riemann.rs`, which checks every riemann-hypothesis pair in both directions.

## Known limitations

- The translation is purely lexical: it doesn't parse Lean. A `:=` in a named argument
  such as `(S := x)` also becomes `vo' dicere`.
- A character literal `'"'` is read as the start of a string, so the code after it
  isn't translated until the next `"`. The round trip still holds.
- Common Mathlib words like `↦`, `refine`, `suffices` and `change` are not in the
  vocabulary yet.

# mk

Simple text preprocessor for content segmentation.

## Installation

### With `cargo`

```shell
cargo install --git https://github.com/x0k/mk.git
```

### With `nix profile`

```shell
nix profile install github:x0k/mk
```

### Prebuilt binaries

Binaries for Linux (x86_64/aarch64) and macOS (x86_64/aarch64) are attached to each [GitHub release](https://github.com/x0k/mk/releases), with checksums in `SHA256SUMS`. Download the archive for your platform, unpack it, and put the `mk` binary on your PATH.

## Syntax

`mkfile` content:

```bash
common content

foo:
    foo segment start

# segment with a dependency
bar: foo
    bar segment content

# multiple segment definition
foo:
    foo segment end
```

`$ mk bar | cat` output:

```bash
common content

foo segment start

# segment with a dependency
bar segment content

# multiple segment definition
foo segment end
```

That's all.

## Input

- Content can be specified via stdin or input files: if stdin is a terminal, files are read; otherwise content is read from stdin, which must not be empty.
- By default, input files matching `[Mm]kfile*` are searched for in the current directory and its parents; the nearest ancestor containing a match wins. Scripts execute with that directory as the working directory, so relative paths in segments are resolved relative to the mkfile.
- Use `-I`/`--input <pattern>` (a glob) to change the input files; the pattern is searched upward the same way.
- Files are read in lexicographic order and concatenated with newlines.

## Output

By default, a temporary file will be created and executed. If you pipe the program to something then the std out will be used. The printer can also be selected explicitly with `-P`/`--printer`:

- `executor` (default on a terminal): write the resolved content to a temporary file, execute it, and exit with its exit code.
- `stdout` (default when piped): print the resolved content to standard output.
- `targets`: list the matching segment names (see [Listing targets](#listing-targets)).
- `desugar-debug`: print the content after syntax desugaring (templates, groups, glob patterns), for debugging mkfiles.

## Syntax sugar

### Groups

- `/` at the end of the segment name defines a group.
- `/` at the beginning of the dependency name indicates that name should be left as is.
- Empty lines inside a group do not end it; only a non-empty line dedented below the group indentation does.

```makefile

foo:
    foo content

group/:
    pushd folder

    bar: /foo
        bar segment content

    baz: bar
        baz segment content

    popd
```

Desugared:

```makefile
foo:
    foo content

group:
    pushd folder

group/bar: foo group
    bar segment content

group/baz: group/bar group
    baz segment content

group:
    popd
```

### Templates

- `@template name:` defines a reusable content template without parameters.
- `@template name parameter:` defines a template with one parameter.
- `@use name` inserts a template without arguments.
- `@use name value` inserts a template and replaces every occurrence of `parameter` in its body with `value`.
- Only one parameter per template is supported.
- The value is the rest of the line after the template name. Leading and trailing whitespace is ignored, internal spaces are preserved, so it can contain spaces without quotes.
- Parameter replacement is literal. Choose distinctive parameter names that do not appear elsewhere in the template body.
- Templates can use other templates with `@use`.
- Template definitions cannot be nested.
- Parenthesized definitions and uses like `@template name(parameter):` and `@use name(value)` are reserved for a future multi-argument syntax.

```bash
@template tasks:
    c:
        pnpm run check
    b:
        pnpm run build

@template package package_dir:
    pushd package_dir
    @use tasks
    popd

basic/:
    @use package packages/basic-theme
```

Desugared:

```makefile
basic:
    pushd packages/basic-theme
basic/c: basic
    pnpm run check
basic/b: basic
    pnpm run build
basic:
    popd
```

Template names and parameters can contain letters, digits, and underscores, and must start with a letter or underscore. A parameter value is inserted verbatim; it can include quotes, commas, parentheses, and shell variables.

### Glob pattern in dependencies list

- [glob implementation](https://docs.rs/glob/latest/glob/struct.Pattern.html).

```makefile
l/lib1/build:
    build lib1

l/lib2/build:
    build lib2

app: l/*/build
    build app
```

Desugared:

```makefile
l/lib1/build:
    build lib1

l/lib2/build:
    build lib2

app: l/lib1/build l/lib2/build
    build app
```

## Listing targets

`mk --printer targets <pattern>` (short: `-P targets`) lists the segment names matching the pattern, one per line. For each of a segment's first lines that contain a `#`, the text after the first `#` is printed under the segment name as a description line; extraction stops at the first line without a `#`:

```makefile
test:
    # Run the test suite
    cargo test

plain:
    echo plain
```

```bash
$ mk -P targets '*'
test
  Run the test suite
plain
```

## Completions

Source completions with `bash`:

`echo "source <(COMPLETE=bash mk)" >> ~/.bashrc`

For other shells see: [clap_complete](https://docs.rs/clap_complete/4.6.12/clap_complete/env/index.html)

## Community

- [Discord](https://discord.gg/hVxFWk7dRn)

## License

MIT

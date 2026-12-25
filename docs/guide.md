## Standards and extensions

ISO 9660 (ECMA-119) is the file system of CD and DVD data discs and of `.iso` images. This crate reads it and does not write it.

A disc can carry up to three sets of names. [`mount`] picks one:

| Tree | Used when | Names |
|---|---|---|
| Rock Ridge | the root folder announces it | long, case-sensitive, with POSIX modes, owners and links |
| Joliet | there is no Rock Ridge and there is a Joliet descriptor | long, Unicode |
| Plain ISO 9660 | neither is there | short, without the `;1` version |

Rock Ridge support covers long names, modes and owners, symbolic links, timestamps, continuation areas and relocated deep folders. A file stored in several extents reads as one file.

## Opening a disc

[`mount`] takes any [`BlockSource`](atlas_fs_core::io::block::BlockSource) whose sectors are the 2,048 bytes of user data, as in an `.iso` file or a drive.

```rust,no_run
use std::path::Path;
use std::sync::Arc;

use atlas_fs_core::fs::FileSystem;
use atlas_fs_core::io::file::FileSource;

# fn main() -> Result<(), atlas_fs_core::error::Error> {
let source = Arc::new(FileSource::open(Path::new("disc.iso"))?);
let disc = atlas_iso9660::mount(source)?;
let info = disc.info();
println!("{} ({:?} bytes)", info.name, info.total_bytes);
# Ok(())
# }
```

Mounting fails when there is no primary volume descriptor, and when its block size or root record cannot be used.

Raw images with 2,352-byte sectors, such as most `.bin` files, are not read. The descriptors are looked for at byte 32768, so later sessions of a multi-session disc are not found. On a disc that also has UDF, this crate shows the ISO 9660 tree.

## Reading files and folders

[`Iso`] implements [`FileSystem`](atlas_fs_core::fs::FileSystem).

```rust,no_run
use atlas_fs_core::error::Result;
use atlas_fs_core::fs::{FileSystem, Stream};
use atlas_fs_core::io::block::BlockSource;

fn read_readme(disc: &atlas_iso9660::Iso) -> Result<Option<Vec<u8>>> {
    let Some(node) = disc.lookup(disc.root(), "readme.txt")? else {
        return Ok(None);
    };
    println!("modified: {:?}", disc.metadata(node)?.modified);
    let content = disc.open(node, Stream::Data)?;
    let mut bytes = vec![0; content.len() as usize];
    content.read_at(0, &mut bytes)?;
    Ok(Some(bytes))
}
```

- **Lookup** is case-sensitive with Rock Ridge and ignores case otherwise.
- **Node ids** are the byte offsets of the directory records, so they are the same on every mount.
- **Times** have the offset from UTC that the disc records. Creation and access times, modes and owners need Rock Ridge.
- **Hidden** entries are listed and marked as hidden.
- **Symbolic links** report their target, and opening one gives the target's bytes.
- **[`extents`](atlas_fs_core::fs::FileSystem::extents)** gives where a file's data is on the disc.

## Safety and limits

- No `unsafe`. The crate forbids it.
- Every offset and length from the disc is checked. Damage is an error, not a panic.
- One folder is read up to [`MAX_DIR_BYTES`], 64 MiB. A larger one is cut off there.
- A fuzz target in `fuzz/` runs the reader on arbitrary bytes.

Not supported:

- Writing, or making images.
- zisofs compression. Such a file reads as its compressed bytes.
- Interleaved files. Such a file does not read correctly.
- El Torito boot images, extended attribute records and Rock Ridge device numbers.

The reader is checked against images made by `genisoimage`.

[`CAPABILITIES`] is the same information as data: each feature, read and write, and how it is known.

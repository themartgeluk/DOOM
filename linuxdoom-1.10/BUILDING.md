# Building Linux DOOM 1.10

This directory contains the classic Linux/X11 DOOM 1.10 source port.

## Requirements

On Debian or Ubuntu:

```sh
sudo apt-get install build-essential libx11-dev libxext-dev libnsl-dev
```

You also need a legally obtained DOOM IWAD (for example, `doom1.wad` or
`doom2.wad`). The source repository does not include game data.

## Build

From this directory, build the normal optimized executable:

```sh
make clean all
```

Build the smaller release executable:

```sh
make release
```

The executable is written to `linux/linuxxdoom` by default. Override the
output directory with `O`:

```sh
make O=build release
```

The build uses GCC-compatible flags, link-time optimization, function/data
sections, linker garbage collection, and stripped release symbols. The release
configuration favors executable size; it is not guaranteed to be faster than
the normal optimized build on every machine.

## Run

Place your IWAD in this directory, or point the game at its directory:

```sh
DOOMWADDIR=/path/to/iwad-directory ./linux/linuxxdoom
```

## Notes

- This is a legacy X11 port, not a modern SDL port.
- The executable requires compatible X11/XShm libraries and a working X server.
- Build artifacts and dependency files are ignored by Git.
- GitHub Actions builds both configurations and uploads the compact executable
  as a short-lived workflow artifact.
- No binary size or runtime benchmark is claimed until the workflow has
  successfully completed and measurements are available.

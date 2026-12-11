# BlipForge

Find FiveM map sprites and turn a TOML file into a standalone blip resource.

## Install

With Rust and Cargo installed, run this from the checkout.

```sh
cargo install --path . --locked
```

## Use

```sh
blipforge search garage
blipforge search 357
blipforge check examples/blips.toml
blipforge export examples/blips.toml
```

Copy the exported `my_blips` folder into your FiveM server's `resources` folder and add `ensure my_blips` to `server.cfg`. To export directly there, pass `--out <resources-directory>`. The parent directory must exist. Export refuses to overwrite a resource folder.

## Config

```toml
resource = "my_blips"

[[blips]]
label = "Legion Garage"
coords = [215.8, -810.1, 30.7]
sprite = "garage"
color = 3
short_range = true
```

Add a `[[blips]]` entry for each map marker. `coords` takes the GTA world coordinates in X, Y, Z order. `sprite` takes a numeric ID or a complete name, with the `radar_` prefix optional. Use the ID when multiple sprites share a name.

`color` defaults to `0`, `scale` to `0.8`, and `short_range` to `false`. Set `short_range` to `true` for a minimap icon that appears when players are nearby.

The bundled catalog comes from the [FiveM blip reference](https://docs.fivem.net/docs/game-references/blips/) and works offline.

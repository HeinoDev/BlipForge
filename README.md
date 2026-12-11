# BlipForge

Place and edit FiveM map blips, search sprites, and export a standalone resource.

## Desktop editor

Download the Windows editor from [GitHub Releases](https://github.com/HeinoDev/BlipForge/releases/latest), or run it from the checkout.

```sh
cargo run --locked --features desktop --bin blipforge-editor
```

Click the map to add a blip, drag to pan, and scroll to zoom. Select a blip to edit its label, sprite, color, and coordinates. Click **Move on map** to reposition it while keeping its elevation. The map supplies X and Y. Set Z using the elevation from in-game coordinates.

Use **Save TOML** to keep an editable project or **Open TOML** to load an existing CLI config. Choose **Export resource** and select your server's `resources` folder, then add `ensure my_blips` to `server.cfg` using the resource name shown by the editor.

Select a blip and choose **Copy Lua** for a ready-to-paste client snippet. Open **Code** to preview and copy Lua, JavaScript, or a TOML entry for that blip.

The editor loads the [GTA V road map](https://github.com/Rendererrr/gtaDiscoveryApi#world-map-domain) and [FiveM sprite previews](https://docs.fivem.net/docs/game-references/blips/) over HTTPS. The sprite catalog, coordinate grid, project files, and resource export work offline.

## Install the CLI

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

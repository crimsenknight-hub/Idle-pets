# Desktop Freeloaders

Desktop Freeloaders is a free, open-source, unofficial fork of [Pitterpat](https://github.com/RephlexZero/pitterpat) by RephlexZero. It adds a Maine Coon and Maine Coon kitten, a home with bowls, gentle care, a wardrobe, idle coins and chests, and other play extras. It stays offline and is licensed under the GNU GPL, version 3.

**[Download Desktop Freeloaders for Windows](https://github.com/crimsenknight-hub/Idle-pets/releases/latest)**

Build it with:

```sh
cargo run --release -p pitterpat
```

The original copyright and credit stay below. Changed files are listed in [NOTICE.md](NOTICE.md).

---

# Pitterpat

This is a modified version of [Pitterpat](https://github.com/RephlexZero/pitterpat) by RephlexZero. The original program, animals, website and licence stay under the GNU General Public License, version 3. Changed files are listed in [NOTICE.md](NOTICE.md). The Maine Coon, home spot, gentle care, wardrobe and play extras were added in this fork. The program still never reads the keyboard. Update checks are off, and they no longer ask the original project for a new version.

The badges below belong to the original project, not this fork.

![Small pastel animals on a hill under the word Pitterpat](assets/card.png)

A small animal that trots after your cursor. It naps when you stop, plays when you wander off, hides when you choose Hide Me!, and lives in your tray. Free and open source, for Windows, Mac and Linux.

## Install

**[Download Desktop Freeloaders](https://github.com/crimsenknight-hub/Idle-pets/releases/latest)**

On Windows, download `IdlePets-windows-x64.zip` from that page, check it against `SHA256SUMS`, unzip it, and run `pitterpat.exe`. You can also run `install.ps1` from this repository. The script installs to `%LOCALAPPDATA%\Programs\IdlePets` with a Desktop Freeloaders shortcut, so it does not overwrite an original Pitterpat install. It needs no administrator rights.

There are no Mac or Linux prebuilt downloads. Build from source with `cargo build --release -p pitterpat`.

To remove a Windows install, quit from the tray, run `install.ps1` with the uninstall action, or delete the IdlePets folder and the Desktop Freeloaders shortcut, and delete the settings folder named in [SECURITY.md](SECURITY.md).

## Is it safe?

You don't have to take our word for it. All the source is here. Check a download from this fork against the `SHA256SUMS` file on [this repository's latest release](https://github.com/crimsenknight-hub/Idle-pets/releases/latest).

The programs are not code-signed, because the certificates cost money every year. Windows SmartScreen and macOS Gatekeeper may therefore warn about a file you downloaded with a browser. That warning means they don't know who made it, not that they found something.

If Microsoft Defender calls it a trojan, that may be a mistake: new programs without a signature are sometimes taken for one. Don't assume it, though. Leave Defender on, and [tell us](https://github.com/crimsenknight-hub/Idle-pets/issues) the exact name it gave. You can also ask [Microsoft to look at the file](https://www.microsoft.com/en-us/wdsi/filesubmission).

[SECURITY.md](SECURITY.md) lists what Pitterpat reads and writes, how to remove every trace of it, and how to report a problem.

## Use

Choose **Settings…** in the tray to open the settings page in your browser. The page and every file it needs are inside the program, and the program serves them only on this computer while the page is in use. The tray menu still has animal, coat, accessory, size, outline, cursor, follow speed, nap delay, frame limit, home, care, wardrobe, toys, sounds, starting with the computer, Hide Me!, Restart and Quit. This build does not check for updates and makes no outside network connection.

**Moving the bed, bowls and toy box.** Double-click the bed, a bowl or the toy box, move the mouse, and click once to put it down. Dragging still works for the bed and bowls.

The same from a terminal:

```sh
pitterpat wear fox.arctic.scarf.120   # animal, coat, accessory, size
pitterpat cursor chevron.sky          # or dot.coral, or off
pitterpat list                        # everything it can wear
pitterpat pause
pitterpat stl fox.stl                 # a 3D-printable model
pitterpat help
```

There are fifty-two animals: cat, maine coon, maine coon kitten, shiba, fox, bunny, panda, capybara, axolotl, frog, duck, penguin, wolf, stoat, ferret, mouse, rat, hedgehog, birb, parrot, gecko, bearded dragon, tortoise, cow, pig, sheep, goat, horse, donkey, chicken, orangutan, monkey, bear, whale shark, shark, dolphin, orca, manta ray, manatee, seal, sea lion, sea otter, sea turtle, octopus, squid, jellyfish, seahorse, eel, clownfish, tang, goldfish and pufferfish. Each has its own coats, so the bear can be brown, black or polar, and does what its owners would hope for. Cats loaf, make biscuits and curl into a shrimp, wolves awoo, frogs puff up their throats, rabbits binky, shibas sploot, pigs wallow, goats faint, donkeys refuse to budge, orangutans shelter under a leaf, monkeys see no evil, bears scratch their backs, seals balance a ball, sea otters crack clams on their chests, pufferfish puff up, squid squirt ink and octopuses wear a shell as a hat. Birds fly to anywhere far away and walk the last bit; penguins get there on their bellies. Sea animals swim through the air as if it were water.

Stroke one with the cursor. Click and it paws at the spot, or click twice to play. Drag one and it dangles from the cursor until you let go. Scrolling pulls the floor from under it, and whirling the cursor round makes it dizzy enough to trip. Follow speed goes from a dawdle to instant, where it stays right beside the cursor.

Choose **Hide Me!** and the animal plays its hiding trick: foxes dig a burrow, ducks dive into a pond, penguins slip under the ice, horses leap into the hay, clownfish snuggle into an anemone and cats find a box. The bed, bowls, name tag, charms, emotes and cursor toy hide with it. Choose Hide Me! again to bring everything back. The program does not watch other windows or ask whether a screen is full.

Everything is kept in `settings.conf`, which is reloaded as soon as you save it: `~/.config/pitterpat` on Linux, `~/Library/Application Support/pitterpat` on Mac, `%APPDATA%\pitterpat` on Windows.

## Film it with OBS

On Windows, OBS can record or stream the animal as a source of its own, with a transparent background:

1. Tick **OBS mode** in the tray menu, or run `pitterpat obs on`.
2. In OBS, add a **Window Capture** and choose `pitterpat.exe`.
3. Set its **Capture Method** to **Windows 10 (1903 and up)**. The automatic choice shows only black.
4. Put the source above your game.

In this mode the animal is drawn on a clear page as big as its screen, which OBS can film as a window. It also has a button in the taskbar, because Windows lets OBS film only windows that have one. Hide Me! still hides it.

## Where it works

| | Pet | Cursor styles |
|---|---|---|
| Windows 10 and 11 | yes | yes |
| macOS 11 and later | yes | no, macOS doesn't let apps change the cursor |
| GNOME | yes, after logging out and in once | yes |
| COSMIC | yes | after logging out and in |
| KDE, Hyprland, Sway | yes | yes |
| Xfce, Cinnamon, MATE | yes | yes |

Hide Me! works on every system this program runs on. OBS mode is only for Windows. The program reads its own monitor positions and sizes so the animal can sit on the right screen. It does not inspect other windows.

Wayland hides the cursor from other programs. On GNOME, Pitterpat adds a small shell extension that tells it where the cursor is; on KDE it loads a KWin script. On other desktops it uses a transparent layer that passes clicks through.

Tested so far: COSMIC, GNOME and the Windows build under Wine. The Mac build and the other desktops compile but nobody has reported back yet, so [please do](https://github.com/crimsenknight-hub/Idle-pets/issues).

## How it moves

Each animal is a small physics simulation with the proportions and weight of the real one. It is told the order in which that animal puts its feet down at each pace, and has a few reflexes for balance. A neural network with 2,673 weights does the rest, 60 times a second. Evolution strategies trained it: try thousands of slightly different networks, keep the direction that moved more naturally, repeat 2,600 times. So the cat walks one foot at a time and trots on diagonal pairs, the rabbit pushes off with both hind legs and lands on its front ones, and the penguin waddles. Flying, belly-sliding and swimming are plain equations, not a network: sharks, eels and fish sweep their tails from side to side, dolphins and manatees beat theirs up and down, mantas, turtles and sea lions row with their fins, and octopuses, squid and jellyfish squeeze, shoot off and glide. The training runs on a CPU, in about two minutes an animal:

```sh
cargo run --release -p pitterpat-gym -- fox 2600
```

Naps, tricks and stretches are posed by hand and blended in with springs. Ears, tails and bellies hang from springs of their own, so they carry on when the animal stops.

The models are not meshes in files. Each is a few dozen rounded shapes in [`animals/`](crates/core/src/animals), melted together, skinned to 33 bones laid out like the real skeleton, with elbows, hocks, a spine and a jaw where they belong, and painted with soft gradients and an ink outline by a small software renderer. The app and the website share all of it.

It uses about 11 MB of memory on Linux and, on a Ryzen 5800X, up to 10% of one core while running or flying, 2% while napping and nothing while hidden. It never reads your keyboard. This fork does not go online.

The Maine Coon starts at home, on a bed you can move by double-clicking it, with a food bowl and a water bowl. Click the bowls to fill them. Click the cat to play for a while, then it goes home. Hunger, thirst, energy, cleanliness and happiness drift slowly and never empty. The tray has Home, Care, Wardrobe and Toys. Size runs from 50% to 200%.

## Build

```sh
cargo run --release -p pitterpat
cd crates/web && trunk serve
```

[AGENTS.md](AGENTS.md) explains the layout and how to add an animal.

## Thanks

To Neko, who has chased cursors since the 1980s. The website's typeface is [Grandstander](https://github.com/Etcetera-Type-Co/Grandstander), under the [Open Font License](crates/web/fonts/OFL.txt).

## Licence

Copyright (C) 2026 RephlexZero. Modifications copyright (C) 2026 the authors of this fork. Pitterpat is free software under the [GNU General Public License, version 3](LICENSE): use it, change it and share it, but anyone who passes on a version must pass on its source under the same licence. It comes with no warranty. See [NOTICE.md](NOTICE.md) for the files this fork changed.

Versions up to 0.3.0 were published under the MIT licence, and copies of those keep it.

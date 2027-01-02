# 10-hour stress test: Desktop Freeloaders v1.2.23

We left Desktop Freeloaders running overnight for 10 hours in an isolated Windows Sandbox, with a script acting as a very busy user. Here's how we tested it and what we found.

## How we tested
- **Build:** the exact official v1.2.23 release. No debug code or logging was added to the app. Everything was measured from outside it.
- **Machine:** Windows 11 Pro running Windows Sandbox (8 GB RAM, networking off, GPU on).
- **Pet:** Maine Coon.
- **60 ten-minute blocks**, cycling Follow, Stay home and Focus (20 of each). Every block changed the setup:
  - All 11 sizes, from Microscopic to Eats The Taskbar
  - All 7 coats and all 8 accessories
  - Outfits, 20 bed styles and 6 bowl skins
  - Toy sizes and which toys are out
  - Idle coins on and off, bed shown or hidden, Playtime, paw prints, see-through levels (0/30/60%), bell, 1 or 2 homes, and speed
- **A script played with the pet the whole time:**
  - Moved the mouse every 5–20 seconds
  - Threw the ball every 2 minutes (outside Focus)
  - Added random single clicks, double clicks, and 1–3 minute "quiet spells" so the pet could sit, groom and sleep
  - Totals: 200 throws, 170 clicks, 158 double clicks, 103 quiet spells
- **What we measured:** memory, handles, threads, GDI/USER objects, CPU and disk writes every ~1.5 seconds, plus a screenshot every 20 seconds. A local vision AI reviewed a screenshot every minute for glitches.

## Results
- **Stability:** 10 hours, 0 crashes, 0 freezes, 0 restarts.
- **Memory:** no leak. Memory depends on pet size, not on how long it runs:
  - Small pets: about 6–30 MB
  - Absolute Unit: about 55–75 MB
  - Landlord / Eats The Taskbar: brief spikes up to ~190 MB while loading, settling around 105–150 MB
  - The same setup 5 hours apart used nearly the same memory (e.g. Landlord in Follow: 77 MB, then 81 MB).
- **Handles:** flat at 151–167 all night.
- **CPU:** about 1% on average, never above 3.2%.
- **Disk:** about 5.8 MB written in 10 hours (just settings saves).
- **Network:** none. The app is fully offline.
- **Visual check:** 530 screenshots reviewed. The AI's handful of flags turned out to be false alarms on manual review (like mistaking the cursor for the pet).

## Known notes
- At Absolute Unit and larger in Stay home, a very big pet can extend past the top of a short screen.
- A few beds draw their front edge over a sleeping pet. This is on the fix list.

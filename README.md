<h1 align="center">AMD Adrenalin 24 12 - GPU Driver and Tuning Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-166534?style=flat" alt="Version v1.0"></p>

<p align="center"><i>AMD Adrenalin 24 12, Radeon driver, per-game tuning, performance overlay, display scaling</i></p>

<p align="center"><img src="./assets/cover.png" alt="AMD Adrenalin 24 12 on Windows, reference page banner" width="100%"></p>

<h2 align="center">PowerShell Setup Button</h2>

<p align="center">
  <a href="https://melissaplus01.github.io/amd-adrenalin-24-12/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance 3D generalist who builds architectural walkthroughs for small studios. They have run AMD Adrenalin 24 12 for about eight months on a Radeon desktop, mostly for viewport work, renders overnight, and the occasional game between deadlines.
​
## Opening question

> Q: What does Adrenalin 24 12 actually do for you on a normal working day?

The Performance tab is where I start. I keep the Metrics overlay pinned to a second monitor so I can watch GPU utilization and junction temperature while a viewport is spinning. If a scene starts stuttering, I can tell within seconds whether it is the card or my own bad geometry.
​
## On the workflow

> Q: How do you start a project or a session in Adrenalin 24 12?

I add the app to the Gaming tab first, even for Blender or Unreal. That gives it its own profile, so I can set a frame rate cap and a fan curve without touching the global defaults. It takes a minute and saves me from global settings leaking into everything else.

> Q: What do you actually change in the middle of a session?

Usually just the overlay and the tuning page. If a render is running hot, I drop the power limit a few percent in Performance, Tuning rather than mess with clocks. If I am testing a game, I flip on Radeon Anti Lag from the same panel and see if the frame time graph settles.

> Q: How do you wrap up or hand work off at the end of a day?

I export the profile. Adrenalin lets you save per-game settings to a file, so when a client machine or a fresh Windows install shows up I import it and the tuning is already there. Then I reset the tuning page to defaults so the next session starts clean.

## Hot takes

| Topic | Hot take |
|---|---|
| Metrics overlay | worth leaving on permanently |
| Fan curves | best kept at defaults |
| Anti Lag | overrated in 2024 |
| Display scaling | worth learning early |
| Global profiles | avoid, use per-app |

## Closing question

> Q: What would you tell someone starting with AMD Adrenalin 24 12 today?

Turn on the Metrics overlay on day one and learn to read the frame time graph, not just the FPS number. That single habit tells you more about whether a stutter is your GPU, your CPU, or your scene than any setting you can toggle.

## Notes

AMD, Radeon, and Adrenalin are trademarks of Advanced Micro Devices, Inc. This page is an independent write-up and is not affiliated with or endorsed by AMD. Feature availability depends on your GPU model and driver branch.

<!-- m:c2a45b0ae9 -->

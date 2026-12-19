# Which Windows agent fits Slack, Notion and the browser?

Review and local tests on 18 December 2026

**Pilot Jump Master first.** Its Windows desktop client and its newer Desks browser driver cover both sides of the problem. Keep Glide as a benchmark and a place to test action rules. Pause the separate overlay, tray and voice build until the pilot shows a gap that justifies maintaining another application.

There is a version split. The [v0.5.9 release](https://github.com/nadkilani/jump-master/releases/tag/v0.5.9) and [v0.5.10 prerelease](https://github.com/nadkilani/jump-master/releases/tag/v0.5.10) are unsigned Windows 11 x64 builds. Neither tag contains the Desks driver. I built the driver from [source revision 3991561](https://github.com/nadkilani/jump-master/blob/3991561682538dea332d5b68bd4f7c7b9adc396e/clients/windows/src/desk.rs). For an immediate browser prototype without that source build, [Playwright](https://playwright.dev/docs/input) passed the same local checks.

## Decide by workflow

| Intended use | First choice | What to customize or check |
|---|---|---|
| Research in a fresh browser | Jump Master Desks | Use its own page controls. Check the destination again after a redirect or new tab. The app selects Edge first and Chrome as a fallback. |
| Work in signed-in Slack or Notion on the web | Dedicated browser for one test workspace | Desks starts signed out and deletes the profile at close. Use manual sign-in during takeover for a one-off test. For repeat use, evaluate a separate, user-managed Playwright profile. Keep everyday browser profiles separate. |
| Operate the browser already on screen | Jump Master Guide or local commands | Select the browser, list controls and distinguish tab strip, address bar and active page. A selected process can include multiple visible windows. Require the intended site, workspace and page before any edit. |
| Slack, Notion and other Electron desktop apps | Jump Master in Guide first, then a supervised test | List controls twice if the first read misses the content. Treat a generic document as ambiguous. Avoid background value replacement for rich text until the app itself confirms the change. |

The [Desks guide](https://github.com/nadkilani/jump-master/blob/3991561682538dea332d5b68bd4f7c7b9adc396e/pc/DESKS.md) explains profile lifetime and takeover. Its selected model and optional checker can receive page screenshots, controls and instructions. The [desktop guide](https://github.com/nadkilani/jump-master/blob/3991561682538dea332d5b68bd4f7c7b9adc396e/pc/README.md) covers Local commands, Guide, app sharing, per-app notes, Ollama and LM Studio. Use Local commands and **List controls** for initial inspection. Treat dry run as a restriction on actions and check the provider separately.

## What worked on this PC

The same [local page](fixture.html) ran in Chrome 159, Edge 159 and a disposable Electron 41.5 window on Windows 11 x64 build 26100. The draft was an editable element with an explicit textbox role. The block had an accessible name and no explicit role. For each edit the page checked for the sample text **and** an `input` event. The preview button had to run its handler. A mock Send button was never targeted.

| Driver and hosts | Search | Draft | Block | Preview |
|---|---:|---:|---:|---:|
| Jump Master v0.5.9 UI Automation, all three | 3/3 | 0/3 | 0/3 | 3/3 |
| Jump Master 3991561 UI Automation, all three | 6/6 | 0/6 | 0/6 | 6/6 |
| Freefall 67d3757 UI Automation, all three | 6/7 | 0/7 | 0/7 | 6/7 |
| Jump Master Desks 3991561, Chrome and Edge | 4/4 | 4/4 | 4/4 | 4/4 |
| Playwright 1.66.1, Chrome and Edge | 4/4 | 4/4 | 4/4 | 4/4 |

**Why the draft scores zero.** In 15 of the 16 Windows UI Automation (UIA) runs, the client reported `ax-value` and the sample text appeared. The editor received no `input` event, so an app using that event to update its state could miss the edit. No UIA run found a named match for the plain block in the client’s filtered element table. In one Freefall run Edge returned no matching page controls at all. The repeat found them. The cause remains unknown.

**Glide was read-only.** In all six launches the first dump missed the fixture controls, even though the browsers already exposed tabs and an address field. All 18 follow-up reads found the controls. Glide classified the message as a field and the block as a generic control. This supports polling for the expected element before choosing a fallback. The password marker never appeared in Glide’s dumps or the tested clients’ element values. That narrow check says nothing about screenshots or general redaction.

These are small repeated checks of two Rust backends and a browser control, with different host coverage. They do not measure model success, application reliability or whether a real editor saved a draft. No installed agent UI, real Slack or Notion workspace, live provider, screenshot upload, global input or message delivery was exercised. [Recorded observations](results.json) and [reproduction steps](REPRODUCE.md) include the missed run.

## What is worth reusing

| Pinned project | License at review | Assessment |
|---|---|---|
| [Jump Master / Freefall PC](https://github.com/nadkilani/jump-master/tree/3991561682538dea332d5b68bd4f7c7b9adc396e/pc) | [MIT](https://github.com/nadkilani/jump-master/blob/3991561682538dea332d5b68bd4f7c7b9adc396e/LICENSE) | Preferred combined pilot. WPF and Python sit above a Rust Windows client. Start with app notes and settings. The [browser implementation](https://github.com/nadkilani/jump-master/blob/3991561682538dea332d5b68bd4f7c7b9adc396e/clients/windows/src/desk.rs) recognizes editable blocks and inserts text through Chromium. It shares types with Freefall’s Rust core, so reusing the whole driver in Glide requires an adapter. |
| [walidboulanouar/freefall](https://github.com/walidboulanouar/freefall/blob/67d375713405aab12cea4bc5eadab121d822af71/clients/windows/README.md) | MIT | Best source for a smaller Rust port. Its [Windows backend](https://github.com/walidboulanouar/freefall/blob/67d375713405aab12cea4bc5eadab121d822af71/clients/windows/src/lib.rs) combines UIA with app-scoped Windows Graphics Capture. Reuse process lifetime checks, window capture and masking first. Its [headless runner](https://github.com/walidboulanouar/freefall/blob/67d375713405aab12cea4bc5eadab121d822af71/clients/core/src/runner.rs#L63-L80) requires a bound app for Background and refuses Drive. |
| [colonelpanic8/freefall](https://github.com/colonelpanic8/freefall/tree/cada01343ea4391dada1fcd25ac2d9ddbeb07dc0) | MIT | Separate Skydive client. Its account entitlement and WebRTC backend make it a poor base for provider choice. The native overlay is relevant later. |
| [saadkamal/opensky](https://github.com/saadkamal/opensky/blob/4c1b65e199a25457c8016cfb10d27100ceb5aba6/docs/commands.md) | MIT | Good alternative for local tab, navigation and shortcut workflows. Its [Windows reader](https://github.com/saadkamal/opensky/blob/4c1b65e199a25457c8016cfb10d27100ceb5aba6/app/controls/windows.js) uses PowerShell and .NET UIA. No rich-editor trial here. |
| [Abhishek764/opensky](https://github.com/Abhishek764/opensky/blob/108f4348c96a6f5eb238335ad5838361fad767e6/src/opensky/elements.py) | MIT | Separate Python implementation with numbered foreground controls alongside screenshots. Useful reference for disambiguating controls. |
| [ThinkFlowLab/openSkydive](https://github.com/ThinkFlowLab/openSkydive/blob/39694a68f80f42a24b31eda403ed422fb5d2993b/docs/private-mode.md) | Apache-2.0 | Consider for an MCP workflow. Its private mode checks generated Python and documents limits on what it can inspect. It cannot guarantee a single browser tab. |
| [Mars-CRM-Agent/OpenSkydive](https://github.com/Mars-CRM-Agent/OpenSkydive/blob/99a24c831304fac1780b33e726d94aa1f7e7d61b/docs/windows-executor.md) | MIT | Its Windows helper documents brief focus for some Electron apps and excludes browsers from that path. Poor fit for a browser-first desktop driver. |
| [lymvista/DeskDive](https://github.com/lymvista/DeskDive/tree/4cff13664fd46baa64ab74f3576700c4dee70ab7) | MIT or Apache-2.0 | Useful for screenshot-driven tasks and stdio MCP. Its [Win32 capture](https://github.com/lymvista/DeskDive/blob/4cff13664fd46baa64ab74f3576700c4dee70ab7/src/desktop/win32/gdi.rs) is pixel-based. The prominent 5.74 ms README measurement used X11. |

Only the first two projects had Windows drivers built and exercised here. Jump Master descends from Freefall, so similar UIA results are correlated. Keep upstream copyright, license and applicable third-party notices with any reused code. No upstream agent implementation was vendored into Glide.

## Pilot before forking

1. **Desktop inspection.** Use a standard account and a disposable test workspace. Select one app and list its controls. Check that channel, recipient, page and editor can be distinguished. Stop if a different window, page or duplicate match appears.
2. **Slack.** In a test channel, search for a known item, prepare a harmless draft and change focus. Verify the same draft through the app and leave it unsent. Block Send, Enter and submit shortcuts for the pilot. Check the channel and workspace again after switching tabs.
3. **Notion.** Use a private scratch page with permission to edit. Typing can update a shared page immediately. Confirm the exact page and block before writing. Check the result after reopening the page, with neighbouring blocks intact. Keep Share, Publish, Move and Delete disabled.
4. **Browser and Electron.** Repeat on both web and desktop. Exercise a new tab, a second workspace and an ambiguous editor. Require a stop on changed context or unverified output. Keep existing sign-ins, credential stores and everyday profiles out of this test.
5. **Customize only confirmed gaps.** A repeat login requirement favors a dedicated browser profile. A missing rich-text event favors a verified foreground editor path with user supervision. In Glide, [chat checks](../../../crates/glide-core/src/risk_gate.rs) use the executable name, which cannot identify a Slack tab. Add site and workspace context before enabling browser writes. Narrow the [editable role check](../../../crates/glide-core/src/observation.rs) before allowing select-all on a document. Keep a single approval decision for each action.

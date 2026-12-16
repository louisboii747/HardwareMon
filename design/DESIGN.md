# HardwareMon desktop navigation

**Current recommendation · A collapsible sidebar with one resource per view.** Use the [editable navigation study](metric-navigation.pen) for the latest proposal. It builds on Refined Native and moves history out of Overview. All ten frames are static, with illustrative telemetry and proposed controls. The original studies below remain available for comparison.

![Five resource rows with a persistent sidebar](previews/navigation/overview.png)

### Choosing a resource

On a wide window, keep the 220-unit sidebar visible. Choosing a metric takes one click from any page. An always-hidden menu would add a step each time someone switches between CPU and memory. Keep labels alongside icons so a storage drive and a memory module are easy to tell apart.

| Destination | What appears first |
| --- | --- |
| [Overview](previews/navigation/overview.png) | One current value per resource. Select the whole row to open its detail view. |
| [CPU](previews/navigation/cpu.png) | Aggregate utilisation. Expand logical CPUs only when investigating uneven load. |
| [Memory](previews/navigation/memory.png) | Used capacity in GiB, a percentage trace, available memory and swap. |
| [GPU](previews/navigation/gpu.png) | Activity and dedicated memory. Temperature access can fail independently. |
| [Storage](previews/navigation/storage.png) | Used and free capacity, with read and write rates below. |
| [Network](previews/navigation/network.png) | Download history, upload rate, link speed and interface. |
| [Settings](previews/navigation/settings.png) | Appearance, start page, navigation and sampling preferences. |
| [Account](previews/navigation/account.png) | Local user and privacy information. Monitoring works without signing in. |

### Resizing and interaction

Below 840 units, or when the sidebar is hidden manually, show a [menu button beside the page title](previews/navigation/compact.png). It opens the [same ordered destinations](previews/navigation/drawer.png) over the current view. Keep Settings and Account at the bottom. Scroll the list at short heights. On narrow Overview layouts, drop the Device column before truncating a reading.

Give the button the accessible name “Show navigation” and expose its expanded state. Move focus to the selected item when opened. Arrow keys move through destinations and Enter selects. Escape dismisses the drawer and returns focus to the button. Selection closes the drawer and moves focus to the new heading. Keep pause state and the selected time range across resources.

Use the host window frame. These studies show the content area at 1000 × 640 and 560 × 640. Use Inter as a system font stand-in, 21 for titles, 15 for navigation, 14 for rows and 30 for the primary reading. The light selection uses white on #3456BA. Use system selection colours for dark and high-contrast appearances. Reserve the chart colour for a single resource per page.

The Linux collector currently covers CPU, memory, swap and uptime. Other resources and preferences illustrate future capabilities. Preserve the destination and show the reason when a sensor is unavailable. Never substitute zero. Native keyboard handling, resizing and theme changes remain untested.

## Original Overview studies

The original B layout compared three histories on one screen. C explores investigating a spike. A focuses on comparing exact readings across many sensors.

These are editable Pen.dev proposals. No direction or desktop toolkit has been adopted. The screenshots use a common synthetic minute so the layouts can be compared. Hardware, operating systems, history, navigation and controls are illustrative. The examples are interchangeable across platforms.

## A · Precision Instrument

[Edit in Pen.dev](precision-instrument.pen) · [Full resolution](previews/precision-instrument.png)

![Linux example with processor trace, 16 logical CPU bars and a sensor table](previews/precision-instrument.png)

Can a few busy threads hide behind an ordinary total? CPU 10 reads 71% while the aggregate reads 36%. The shared baseline of the two bar columns makes that difference visible. The table keeps units and kernel sources alongside the readings.

- Use a separate system title bar, underlined tabs and a compact Pause button. Keep settings at the trailing edge.
- Set IBM Plex Sans at 20 for hardware, 16 for sections, 14 for rows and 12 to 13 for ticks and controls. Use IBM Plex Mono at 14 for the table and 24 for the aggregate. Right-align numeric columns.
- Use a 4-unit step, 8-unit cell padding, 24-unit margins and 36-unit rows. Draw a single blue trace with 25-point grid intervals. Show unavailable states in the current column and leave extrema empty.
- Below 960 units, move logical CPUs into a disclosure and collapse Source first, then extrema. Scroll large core lists independently of the summary. Keep the sensor name and current value together.

The table and bars are straightforward native primitives. Memory and GPU trends are harder to compare here. Long source names and large CPU counts need more space.

## B · Refined Native

[Edit in Pen.dev](refined-native.pen) · [Full resolution](previews/refined-native.png)

![Mac example with a source list and three aligned resource histories](previews/refined-native.png)

The first column pairs each current reading with its hardware context. The second shows whether the reading is rising or settling. Memory shows both 13.2 GiB and 41.3% so its graph can use the same percentage scale as CPU and GPU.

- Use the host window controls, a collapsible 218-unit source list, a range menu and Pause. A tinted selection and heavier label identify the current destination. Selecting a resource row opens the same destination as its sidebar item.
- Inter stands in for system UI text. Use 18 semibold for the title, 15 semibold for resources, 14 for details, 12 to 13 for axes and controls, and 30 semibold with tabular figures for current readings.
- Use a 4-unit step, 8-unit control gaps, 28-unit content insets and 185-unit resource rows. Separate rows with one rule. Use a 50% guide and label only the ends and midpoint of the minute.
- Below 900 units, collapse the source list into the toolbar. Below 680, place each graph beneath its value and move secondary details into the resource view. Keep a missing resource's name and reason in its row.

This direction has the lowest interaction complexity. Its familiar layout leaves less room for per-core detail and exact historical comparisons.

## C · Performance Workstation

[Edit in Pen.dev](performance-workstation.pen) · [Full resolution](previews/performance-workstation.png)

![Windows example with three time-aligned plots and a pinned sample inspector](previews/performance-workstation.png)

At 14:32:41 CPU reaches 82% while GPU reads 34%. The GPU peak comes later. A single cursor lets the reader compare one instant across all three plots. The left values remain anchored to the pause time, 19 seconds later.

- Use system chrome, labelled tabs, a segmented range selector and Pause or Resume. Keep the pinned timestamp above the inspector. Show access errors beside the affected metric, as with GPU temperature.
- Use Geist at 16 for the inspector heading, 14 for labels and 13 for detail. Use Geist Mono at 25 for time, 23 for readings and 12 for axes.
- Use a 4-unit step, 8-unit control gaps, 24-unit margins and a 280-unit inspector. Give CPU the tallest lane. Align every plot to one time axis. Outline the cursor intersections so they remain visible without colour.
- Below 980 units, move the inspector below the plots. Below 720, collapse the tabs into a view menu and show the pinned values beside their resource names. Preserve one horizontal scale across lanes.

This is the most original direction and the most demanding to implement. It needs synchronized hit testing, keyboard traversal, time alignment and an accessible equivalent for the cursor.

## Theme tokens

Values are hex sRGB. The rendered variants are A light, B light and C dark. Other rows are proposed mappings. Use the host appearance and high-contrast settings. Let system selection and focus colours override the defaults.

| Theme | Canvas | Chrome | Text | Secondary | Rule | CPU / focus | Memory | GPU |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A light | FBFCFD | EDF2F6 | 172531 | 4F6371 | D5DFE6 | 125BC5 | 007568 | 9B4A16 |
| A dark | 131A22 | 1C2631 | F1F6FA | AFC0CE | 364555 | 83B8FF | 65D4BE | FFAB72 |
| B light | FFFFFF | EFF3F6 | 18222D | 536171 | DFE5E8 | 245EC5 | 007567 | A04D1E |
| B dark | 171A1E | 22272D | F3F5F7 | B2BDC9 | 39434D | 8AB9FF | 6DD8BE | FFB181 |
| C light | F9FBF8 | EDF1ED | 18221D | 4B5C54 | D3DDD6 | 426900 | 155D94 | 984410 |
| C dark | 15191C | 1C2226 | F3F6F7 | A9B6BE | 343D43 | B6E46D | 78BDF5 | FFAA72 |

A reserves colour for CPU and selection. B uses 194E9F on D9E6F9 for its selected row. C uses the rule colour behind the active range. Plot fills use the trace colour at about 9% opacity. Grid lines are secondary guides. Labels and the solid trace carry the reading.

## Shared behaviour and data

- Use logical units, native title bars, system menus and platform shortcuts. Keep the HardwareMon mark in one colour. Use native tabular figures or a fixed-width fallback. Allow names to wrap and vertical scrolling at larger text sizes.
- Give every control a keyboard focus outline at least 2 units wide. Hover highlights the target, pressing darkens or lightens its surface, and disabled actions explain why. Tab moves between groups. Arrows traverse items. Enter activates. Space toggles a focused pause control. In C, arrows move the pinned time by one sample and Escape clears it.
- Pause freezes the displayed time range. Resume returns to the latest snapshot. Show observation time and age when inspecting a sample. Offer a text equivalent with name, value, unit, time and availability. Avoid announcing every tick. Honour reduced motion and avoid interpolated animation.
- Plot one point per second for this example, including both endpoints. Keep utilisation at 0 to 100%. Use straight 2.2-unit strokes. Break lines and fills at missing intervals. For long windows preserve extrema within each pixel column. Calculate statistics only over valid samples in view.
- Show measured zero literally. Use Unsupported for a missing capability, Access denied for a permission failure, Read failed for a collection error and Stale with last observation time for expired data. While waiting for a second CPU observation, say Waiting for next sample. Never plot a missing reading at zero.

The [current Linux collector](../crates/collectors/linux/README.md) supplies CPU utilisation, per-logical-CPU frequency, topology, uptime, physical memory and swap. Linux used memory is total minus available. Cached memory is not an additional allocation. Apply each platform's own documented memory semantics. Avoid adding shared GPU memory to system RAM.

The [telemetry model](../docs/telemetry.md) distinguishes unavailable readings from measured values. GPU readings, Windows and macOS collectors, history and these screens remain proposals. The [architecture](../docs/architecture.md) calls for in-process Rust snapshots, a planned Rust desktop renderer on Windows and Linux, and SwiftUI on macOS. The designs need text, lines, paths, lists and native controls. They require no browser runtime.

## Review record

Inspected all three 1120 × 740 frames in Pen.dev and exported 2× previews. A now spells out extrema and explains memory accounting. B places the percentage beside the memory label and reduces repeated time labels. C distinguishes the paused endpoint from the pin and keeps the RAM label clear of the axis. Secondary text against chrome measured 5.55:1 in A, 5.68:1 in B and 7.75:1 in C. Native resizing, assistive technology, keyboard behaviour and alternate themes still need prototype testing.

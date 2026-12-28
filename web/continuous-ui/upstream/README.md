# Continuous UI for Generative Media

This prototype explores **Continuous UI**, where progressive disclosure, semantic zoom, and functional motion replace abrupt screen transitions. Keeping overview and detail on one spatial canvas lets people inspect dense material without losing their place.

[**Live App**](https://chuanqisun.github.io/continuous-ui/) | [**Soundboard**](https://chuanqisun.github.io/continuous-ui/soundboard) | [**YouTube Demo**](https://www.youtube.com/watch?v=ThIGrhWFhzk) | [**Instagram Reel**](https://www.instagram.com/reels/DhR0kO3NiWW/)

![Continuous UI for Generative Media in Elite theme, showing focal cards unfolding, semantic zoom, and continuous view switching across Stellar, Orbit, and Spectra](./public/media/hero-elite.gif)

---

## Why Continuous UI?

Many AI interfaces pull in two directions. Chat threads hide how ideas connect, while dashboards scatter attention across tabs, drawers, and modals. Every hard cut forces people to rebuild their mental map.

Continuous UI takes a middle path built on focus-plus-context perception, object constancy, and spatial memory:

> **Progressive Disclosure + Semantic Zoom + Functional Choreography → Continuous UI**

Instead of jumping between screens, every item lives on one canvas. Attention or zoom expands an item from a compact label into a full-screen detail view while surrounding items remain visible in the periphery. Motion here is functional: it bridges each layout change so people can follow where items came from and where they go.

---

## Key Interaction Highlights

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>1. Continuous on an Abstraction Scale</h3>
      <p>
        <img src="./public/media/01-abstraction-scale.gif" alt="Continuous progressive disclosure across card sizes and fluid list column" width="100%" />
      </p>
      <p>
        A radial focus lens and a fluid list adjust information density without modals. As the lens nears a card, CSS <code>@container</code> queries reveal more detail as the box grows: first a title, then a summary, then attribute bars, and finally links and notes. Neighboring cards shift aside around the focal card so surrounding structure stays legible.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>2. Continuous Across View Switching</h3>
      <p>
        <img src="./public/media/02-view-switching.gif" alt="Continuous morphing across Stellar, Orbit, Matrix, and Spectra views with attribute sorting" width="100%" />
      </p>
      <p>
        Changing how data is arranged need not break object constancy. When a user switches among a cluster (<strong>Stellar</strong>), a radial ring (<strong>Orbit</strong>), a ranked grid (<strong>Matrix</strong>), and a stacked list (<strong>Spectra</strong>), the same cards glide into their new positions. Sorting the grid or list by different attributes animates those same cards into rank order, preserving spatial memory across views.
      </p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>3. Zoom as Navigation</h3>
      <p>
        <img src="./public/media/03-zoom-navigation.gif" alt="Continuous semantic zoom into full-viewport detail view and neighbor traversal" width="100%" />
      </p>
      <p>
        Semantic zoom replaces page navigation and modal overlays. Zooming into a card expands it from a small landmark into a full-viewport detail view with linked neighbors and breakdown charts. From that full view, users can jump to a related card and zoom back out to return to the overview.
      </p>
    </td>
    <td width="50%" valign="top">
      <h3>4. Consistent Interaction Across Mouse &amp; Gesture</h3>
      <p>
        <img src="./public/media/04-mouse-gesture-parity.gif" alt="Unified manipulation across mouse drag/zoom and dual-hand MediaPipe gestures" width="100%" />
      </p>
      <p>
        Mouse, touch, and webcam hand tracking share one manipulation model. Hovering, pinning, dragging, panning, and zooming behave consistently across inputs. In dual-hand mode, spreading the left thumb and index finger drives zoom while the right hand aims and pinches to click, drag, or pan, paired with on-screen reticles and subtle audio cues.
      </p>
    </td>
  </tr>
</table>

---

## Design Concepts at a Glance

| Principle                  | How It Works                                                                                                                                         |
| -------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Continuous UI**          | Overview and detail share one canvas through positioned HTML cards, CSS `@container` queries, and functional motion instead of modals or page cuts.  |
| **Abstraction Scale**      | Lens proximity, row height, and zoom scale each card from a compact tag to a full-screen view without layout jumps.                                  |
| **View Switching**         | Four layouts (`Stellar`, `Orbit`, `Matrix`, `Spectra`) and attribute sorting move the same cards across views.                                       |
| **Zoom as Navigation**     | Focal zoom bridges overview and detail, while neighbor links let users step across related cards before zooming back out.                            |
| **Mouse & Gesture Parity** | One controller handles mouse, touch pinch, and MediaPipe hand tracking (`L` spread to zoom, `R` pinch to click, drag, or pan) with consistent rules. |

---

## Sound Design Process

Subtle audio cues reinforce focus locks, zoom steps, view switches, drags, and full-view transitions. The Web Audio API synthesizes every sound at runtime without external audio files.

Because repetitive UI audio can cause fatigue, we tuned the cues in a standalone [**Procedural Studio Soundboard**](https://chuanqisun.github.io/continuous-ui/soundboard):

- **Three palettes:** **Flight** mimics hardware switches and rotary clicks; **Monolith** pairs dry clicks with low-end impacts; **Aether** uses soft tonal glass intervals.
- **Side-by-side auditioning:** Designers can trigger each of the 11 cues individually, compare all three packs back to back (`1 → 2 → 3`), and inspect the live waveform and spectrum.
- **Interactive UI sandbox:** Designers can test each pack on hover cards, zoom controls, tabs, drawers, and a draggable handle, catching harsh transients and pitch fatigue before wiring cues into the main canvas.

---

## Limitations & Future Work

- **Pre-generated demo content:** The cards, scores, and links use mock data (set around a space-habitat theme) so we can focus on interaction mechanics without waiting for live model output.
- **Real-time generative content:** For live generative workflows, see [**Spaceship IDE**](https://github.com/chuanqisun/spaceship). The two projects complement each other: Spaceship IDE generates content in real time, while this prototype explores continuous navigation and reading.
- **Gesture ergonomics:** Webcam hand tracking shows that mouse interactions can transfer to gestures, yet holding arms in mid-air and calibrating pinches is not comfortable for long sessions.
- **Voice interaction:** Pairing voice commands with pointing and gesture remains open for future design.

---

## Local Development

```bash
npm install
npm run dev
```

---

## Citation

If this prototype informs your research or design work, please cite it as:

```bibtex
@misc{sun2026continuous_ui,
  author       = {Sun, Chuanqi},
  title        = {Continuous {UI} for Generative Media},
  year         = {2026},
  publisher    = {GitHub},
  howpublished = {\url{https://github.com/chuanqisun/continuous-ui}},
  note         = {Demo: \url{https://chuanqisun.github.io/continuous-ui/}}
}
```

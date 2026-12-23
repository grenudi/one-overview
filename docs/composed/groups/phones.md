<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Linux on phones

Mainline Linux brought to phones, one part of the hardware at a time, and the tools that do it. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Linux on phones"]
    device_template[("device-template")]
    google_walleye_lab[("google-walleye-lab")]
    linux[("linux")]
    linux_phone_docs[("linux-phone-docs")]
    lpoco["lpoco"]
    lpoco_attended["lpoco-attended"]
    lpoco_bringup["lpoco-bringup"]
    lpoco_ffs_acm["lpoco-ffs-acm"]
    lpoco_health["lpoco-health"]
    lpoco_host["lpoco-host"]
    lpoco_lab["lpoco-lab"]
    lpoco_layer["lpoco-layer"]
    lpoco_manifest["lpoco-manifest"]
    lpoco_tone["lpoco-tone"]
    osfact["osfact"]
    surya_lab[("surya-lab")]
    sxmo_deviceprofiles["sxmo-deviceprofiles"]
  end
  google_walleye_lab --> lpoco_attended
  google_walleye_lab -.->|builds| linux
  google_walleye_lab -.->|runs| lpoco_bringup
  google_walleye_lab -.->|runs| lpoco_lab
  google_walleye_lab -.->|runs| osfact
  google_walleye_lab ==>|ships| lpoco_health
  lpoco_attended --> lpoco_manifest
  lpoco_attended -.->|runs| lpoco_bringup
  lpoco_attended -.->|runs| lpoco_lab
  lpoco_bringup --> lpoco_manifest
  lpoco_bringup --> osfact
  lpoco_health --> lpoco_tone
  lpoco_host --> lpoco_manifest
  lpoco_lab --> lpoco_host
  lpoco_lab --> lpoco_manifest
  lpoco_lab --> lpoco_tone
  lpoco_lab --> osfact
  lpoco_lab -.->|runs| lpoco_bringup
  lpoco_layer --> lpoco_manifest
  lpoco_layer --> osfact
  lpoco_manifest --> osfact
  surya_lab --> lpoco_attended
  surya_lab -.->|builds| linux
  surya_lab -.->|runs| lpoco_lab
  argenv["argenv"]
  ideal_agent["ideal-agent"]
  ideal_knowledge_base["ideal-knowledge-base"]
  land["land"]
  rhizoid["rhizoid"]
  tad["tad"]
  this -->|built with by 12| argenv
  lpoco_lab --> ideal_agent
  this --o|follows by 4| ideal_knowledge_base
  this -.->|runs by 2| land
  linux_phone_docs -.->|runs| rhizoid
  lpoco_lab -.->|runs| tad
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [device-template](https://github.com/linux-phone-oco/device-template) | A new phone's lab is a new device.toml: the conveyor (devlab) for any postmarketOS phone - surya was the first, not the mould | phone's lab | follows ideal-knowledge-base |
| [google-walleye-lab](https://github.com/linux-phone-oco/google-walleye-lab) | The bring-up lab for the Google Pixel 2 (walleye, MSM8998): mainline Linux, fastboot-first, Android kept as the reference | phone's lab | built with argenv, built with lpoco-attended, builds linux, runs lpoco-bringup, runs lpoco-lab, runs osfact, ships lpoco-health, follows ideal-knowledge-base |
| [linux](https://github.com/grenudi/linux) | Mainline Linux kernel work for Qualcomm SM7150 phones - patches on their way upstream. | fork of [sm7150-mainline/linux](https://github.com/sm7150-mainline/linux) |  |
| [linux-phone-docs](https://github.com/linux-phone-oco/docs) | The project's memory: which phone does what, how we know, why we decided, what is next. | knowledge base | runs rhizoid, follows ideal-knowledge-base |
| [lpoco](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/lpoco) | lpoco: one front door for the linux-phone-oco tools - `lpoco NAME args` runs `lpoco-NAME` | tool | built with argenv |
| [lpoco-attended](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/attended) | lpoco attended: a lane's attended procedure as a plain list of named steps that each stop the run, with --dry-run and a log | tool | built with argenv, built with lpoco-manifest, runs lpoco-bringup, runs lpoco-lab |
| [lpoco-bringup](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/bringup) | lpoco bringup: the host side of bringing a phone up - boot images made, read and checked against the device's manifest | tool | built with argenv, built with lpoco-manifest, built with osfact |
| [lpoco-ffs-acm](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/ffs-acm) | lpoco-ffs-acm: helpers a phone's init and lab run on the phone - console-scale, which sets the console font from the panel's own size, a serial console through FunctionFS (one class-2 interface, a pty shell bridged to the bulk endpoints), and restart2, which restarts it into its bootloader | tool | built with argenv |
| [lpoco-health](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/health) | The phone's health, measured on the phone: one suite that runs scheduled tests, gathers their results, and switches tests on or off with a reason | tool | built with argenv, built with lpoco-tone |
| [lpoco-host](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/host) | lpoco host: the lab host prepared from the lab's and each device's declarations - udev access for gadget serials, modules, the host's tools at their pins | tool | built with argenv, built with lpoco-manifest, runs land |
| [lpoco-lab](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/devlab) | The device lab for Linux phones: reach a phone, try a kernel, test - for any device, from its manifest | tool | built with argenv, built with ideal-agent, built with lpoco-host, built with lpoco-manifest, built with lpoco-tone, built with osfact, runs land, runs lpoco-bringup, runs tad |
| [lpoco-layer](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/layer) | lpoco layer: a phone's device layer, declared once in device.toml [layer], packed into apk, deb, rpm and archlinux packages through nfpm | tool | built with argenv, built with lpoco-manifest, built with osfact |
| [lpoco-manifest](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/manifest) | lpoco manifest: device.toml declared once - the types every lpoco program reads, unknown fields refused, its JSON Schema projected | library | built with argenv, built with osfact |
| [lpoco-tone](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/tone) | Make a test tone, and find it in a recording - so a device's speaker can test its microphone | tool | built with argenv |
| [osfact](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/osfact) | osfact (os-factory): a device's installable image and its install command, from the device's declaration, a distro profile and the proven parts - any distro, any device | tool | built with argenv |
| [surya-lab](https://github.com/linux-phone-oco/surya-lab) | The bring-up lab for the POCO X3 NFC (SM7150) as a daily-driver Linux phone: device-tree audits, safe flashing, experiments. | phone's lab | built with lpoco-attended, builds linux, runs lpoco-lab, follows ideal-knowledge-base |
| [sxmo-deviceprofiles](https://github.com/linux-phone-oco/sxmo-deviceprofiles) | Sxmo device profiles for Linux phones - tested here, then sent upstream to sxmo-utils | packages, paused |  |

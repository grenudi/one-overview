# Linux on phones

Mainline Linux brought to phones, one part of the hardware at a time, and the tools that do it. [The whole web](README.md). [What the links mean](README.md#what-the-links-mean).

![Linux on phones and what it is tied to](pictures/group-phones.svg)

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [device-template](https://github.com/linux-phone-oco/device-template) | A new phone's lab is a new device.toml: the conveyor (devlab) for any postmarketOS phone - surya was the first, not the mould | phone's lab | [its ties](thing-device-template.md) |
| [google-walleye-lab](https://github.com/linux-phone-oco/google-walleye-lab) | The bring-up lab for the Google Pixel 2 (walleye, MSM8998): mainline Linux, fastboot-first, Android kept as the reference | phone's lab | [its ties](thing-google-walleye-lab.md) |
| [image-install](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/image-install) | image-install: puts a device's image files on the device, from its image set and the \[install\] of its declaration, and takes it back | tool | [its ties](thing-image-install.md) |
| [image-set](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/image-set) | image-set.json, the files one run made for one device, each with its format, size and sha256: what osfact writes and an installer reads | library | [its ties](thing-image-set.md) |
| [linux](https://github.com/grenudi/linux) | Mainline Linux kernel work for Qualcomm SM7150 phones - patches on their way upstream. | fork | [its ties](thing-linux.md) |
| [linux-phone-docs](https://github.com/linux-phone-oco/docs) | The project's memory: which phone does what, how we know, why we decided, what is next. | knowledge base | [its ties](thing-linux-phone-docs.md) |
| [lpoco](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/lpoco) | lpoco: one front door for the linux-phone-oco tools - \`lpoco NAME args\` runs \`lpoco-NAME\` | tool | [its ties](thing-lpoco.md) |
| [lpoco-attended](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/attended) | lpoco attended: a lane's attended procedure as a plain list of named steps that each stop the run, with --dry-run and a log | tool | [its ties](thing-lpoco-attended.md) |
| [lpoco-bringup](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/bringup) | lpoco bringup: the host side of bringing a phone up - boot images made, read and checked against the device's manifest | tool | [its ties](thing-lpoco-bringup.md) |
| [lpoco-ffs-acm](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/ffs-acm) | lpoco-ffs-acm: helpers a phone's init and lab run on the phone - console-scale, which sets the console font from the panel's own size, a serial console through FunctionFS (one class-2 interface, a pty shell bridged to the bulk endpoints), and restart2, which restarts it into its bootloader | tool | [its ties](thing-lpoco-ffs-acm.md) |
| [lpoco-health](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/health) | The phone's health, measured on the phone: one suite that runs scheduled tests, gathers their results, and switches tests on or off with a reason | tool | [its ties](thing-lpoco-health.md) |
| [lpoco-host](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/host) | lpoco host: the lab host prepared from the lab's and each device's declarations - udev access for gadget serials, modules, the host's tools at their pins | tool | [its ties](thing-lpoco-host.md) |
| [lpoco-lab](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/devlab) | The device lab for Linux phones: reach a phone, try a kernel, test - for any device, from its manifest | tool | [its ties](thing-lpoco-lab.md) |
| [lpoco-layer](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/layer) | lpoco layer: a phone's device layer, declared once in device.toml \[layer\], packed into apk, deb, rpm and archlinux packages through nfpm | tool | [its ties](thing-lpoco-layer.md) |
| [lpoco-lease-petter](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/lease-petter) | lpoco-lease-petter: pet the hardware watchdog while the boot's window is open or a lease the host renews is ahead; else, or at the hard limit where the line has one, restart the phone | tool | [its ties](thing-lpoco-lease-petter.md) |
| [lpoco-manifest](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/manifest) | lpoco manifest: device.toml declared once - the types every lpoco program reads, unknown fields refused, its JSON Schema projected | library | [its ties](thing-lpoco-manifest.md) |
| [lpoco-root-finder](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/root-finder) | lpoco-root-finder: find the root of ours on the one partition of a name, reading only, say what was found as one declared line, and restart by a word if asked | tool | [its ties](thing-lpoco-root-finder.md) |
| [lpoco-tone](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/tone) | Make a test tone, and find it in a recording - so a device's speaker can test its microphone | tool | [its ties](thing-lpoco-tone.md) |
| [osfact](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/osfact) | osfact (os-factory): the images of a device, from the device's declaration, a distro profile and the proven parts - any distro, any device | tool | [its ties](thing-osfact.md) |
| [surya-lab](https://github.com/linux-phone-oco/surya-lab) | The bring-up lab for the POCO X3 NFC (SM7150) as a daily-driver Linux phone: device-tree audits, safe flashing, experiments. | phone's lab | [its ties](thing-surya-lab.md) |
| [sxmo-deviceprofiles](https://github.com/linux-phone-oco/sxmo-deviceprofiles) | Sxmo device profiles for Linux phones - tested here, then sent upstream to sxmo-utils | packages, paused | [its ties](thing-sxmo-deviceprofiles.md) |
| [text-tidy](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/text-tidy) | text-tidy: tracked text holds stand-ins for hardware addresses, network addresses, IMEI and serial numbers; check refuses anything else, mask puts the stand-ins in | tool | [its ties](thing-text-tidy.md) |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)

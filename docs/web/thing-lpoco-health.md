# lpoco-health

The phone's health, measured on the phone: one suite that runs scheduled tests, gathers their results, and switches tests on or off with a reason

Home: [lpoco-health](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/health). In: [Linux on phones](group-phones.md).

[How it stands now](https://github.com/grenudi/one-overview/blob/now/now/thing-lpoco-health.md): what it is doing, what it waits on and what comes next.

![lpoco-health with all its ties](pictures/thing-lpoco-health.svg)

- [google-walleye-lab](thing-google-walleye-lab.md) ships lpoco-health
- lpoco-health is built with [argenv](thing-argenv.md)
- lpoco-health is built with [lpoco-tone](thing-lpoco-tone.md)
- lpoco-health runs [lpoco-host](thing-lpoco-host.md)
- lpoco-health is released with [lpoco](thing-lpoco.md)
- [lpoco-lab](thing-lpoco-lab.md) is built with lpoco-health
- [lpoco-manifest](thing-lpoco-manifest.md) knows lpoco-health
- [surya-lab](thing-surya-lab.md) ships lpoco-health

[What the links mean](README.md#what-the-links-mean).

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)

# lpoco-host

lpoco host: the lab host prepared from the lab's and each device's declarations - udev access for gadget serials, modules, the host's tools at their pins

Home: [lpoco-host](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/host). In: [Linux on phones](group-phones.md).

[How it stands now](https://github.com/grenudi/one-overview/blob/now/now/thing-lpoco-host.md): what it is doing, what it waits on and what comes next.

![lpoco-host with all its ties](pictures/thing-lpoco-host.svg)

- [lpoco-health](thing-lpoco-health.md) runs lpoco-host
- lpoco-host is built with [argenv](thing-argenv.md)
- lpoco-host is built with [lpoco-manifest](thing-lpoco-manifest.md)
- lpoco-host runs [land](thing-land.md)
- lpoco-host is released with [lpoco](thing-lpoco.md)
- lpoco-host knows [lpoco](thing-lpoco.md)
- lpoco-host knows [lpoco-lab](thing-lpoco-lab.md)
- [lpoco-lab](thing-lpoco-lab.md) is built with lpoco-host

[What the links mean](README.md#what-the-links-mean).

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)

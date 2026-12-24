# image-install

image-install: puts a device's image files on the device, from its image set and the \[install\] of its declaration, and takes it back

Home: [image-install](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/image-install). In: [Linux on phones](group-phones.md).

[How it stands now](https://github.com/grenudi/one-overview/blob/now/now/thing-image-install.md): what it is doing, what it waits on and what comes next.

![image-install with all its ties](pictures/thing-image-install.svg)

- [google-walleye-lab](thing-google-walleye-lab.md) runs image-install
- image-install is built with [argenv](thing-argenv.md)
- image-install is built with [image-set](thing-image-set.md)
- [lpoco-lab](thing-lpoco-lab.md) is built with image-install
- [lpoco-manifest](thing-lpoco-manifest.md) is built with image-install
- [surya-lab](thing-surya-lab.md) runs image-install

[What the links mean](README.md#what-the-links-mean).

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)

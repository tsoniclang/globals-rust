import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(import.meta.dirname, "../..");
const compiler = process.env.TSONIC_ROOT ?? join(root, "../tsonic");
const moduleFile = join(compiler, "test/architecture/native-files.mjs");
const { checkNativeFiles } = await import(pathToFileURL(moduleFile).href);

const approved = [];
// Frozen unapproved source. Retire a row with its file. Never add rows here.
const remaining = [
    ["src/console.rs", 185, "4e96c394b9719eb1a6f7052acf1b9c3629cba9660d92a92ba92e0a00315e6b3c"],
    ["src/crypto/bytes.rs", 39, "06f262c3679213a25ee4555794b3d0f9c23f18a88818401841f762ab0598f529"],
    ["src/crypto/cipher.rs", 170, "a97ecefce01c55ada1be87c46aece639ebaf556dd710c63d42914ea8750fab08"],
    ["src/crypto/derive.rs", 79, "94ae894a0d9ad22ceda4f3b58fe02ebac89fbcfae1dc617835a631e6daf7336d"],
    ["src/crypto/fields.rs", 166, "59610cb71792177635569976fdc4bab6f81925c5fca563c9205ca1212def8448"],
    ["src/crypto/handles.rs", 91, "d01a920fd1ba23d7a76f8fe3d578ee5e863dc676213956a2ef38144d7b28c1e6"],
    ["src/crypto/keys.rs", 197, "3ad6c2cd611d6a35d6ac9e895045f9c84dfae2c514f8f2cb91a3e9bf3aed1883"],
    ["src/crypto/signature.rs", 99, "b19520a8354ab0751f23dc54d7a8470c84c3e6926b001cd63904bff64c125a89"],
    ["src/date.rs", 79, "cd03dff25699e3ee01feec883afd44915d74890a390bd51c3720ec0c6e5404cc"],
    ["src/events/wake.rs", 42, "09c9203f5b0a361c3b8acb5dcd1b047c675a9aa164958ef4ac5376faf9c24d26"],
    ["src/fetch/blob.rs", 42, "bed22ccc0e911c84d1ea7d92142a47ecf6287989dc891d90161ab5c5b0a6e3c5"],
    ["src/fetch/pool.rs", 27, "853bbaadbafc88cd3b4d8a41777004dc80b825310d796ab9b3103075c5936817"],
    ["src/intl/collator.rs", 96, "e88f7ab2b39844ce6e524ab18d373d384d6af1887f28ecb8dd9c9c82636e8099"],
    ["src/intl/dates.rs", 179, "ac65ef2a497039f5b9f3e01967e2586aa7bf28df174dcbcd4d87ccd36be4d7d7"],
    ["src/intl/display.rs", 114, "83c9a8b1a69718081157d7c61525b21a4a32adc26722502ac9d6d33d017a5620"],
    ["src/intl/icu.rs", 22, "887924ccfa18f36b5c67c8a0c659ff51fe68892dafefc94ed40f895e29996efc"],
    ["src/intl/lists.rs", 32, "30be495378f7e60f2bb47aeaa1e74a3a0617d2c1cb9365c1cf57e49c3b4db55f"],
    ["src/intl/locale.rs", 71, "051b612e5851344a5e40c67351f2ed10286ff5e2d8ac0233f47378bdd62037b3"],
    ["src/intl/numbers.rs", 141, "9bd6abd50060cf208192a716c9c12d7676be96388f1da5856323c90f4a342b7d"],
    ["src/intl/parts.rs", 221, "78a543338de0bbd0c16dcb5f1d5227522cacbe7ac7606adb2e174a4e744a32a2"],
    ["src/intl/plurals.rs", 73, "bfada6dfe75da27e2e939ea0c9ee71974dbb99c2cfacd8ef759e918072135d5c"],
    ["src/intl/relative.rs", 46, "faf20c440e6ee59a4dd7396731c1ea29c9116b418d2f9e747949a0d93c3be61b"],
    ["src/intl/segmenter.rs", 56, "a97fc7fa534b0cc6f206b7b81874a4accdbe5fb74cf179264b22cb5cc0eac61e"],
    ["src/intl/service.rs", 285, "895114c0c6cf3dfc3642f1f076f06a7201d093be156bc5dc54893fca6f530e1b"],
    ["src/intl/tags.rs", 38, "4bafcd96400ed9443ff2865db9cf0e0930362f046dae9d3ac83f327e0ed9d165"],
    ["src/intl/values.rs", 127, "de1a6de090df221642a69dc36c27fd8119d5bca0a6003625b6999478b7444a9d"],
    ["src/math.rs", 124, "09d798148183da47d8b75f7c55d70aa292ebcbf395c68ba85006a85b7068fe91"],
    ["src/native.rs", 47, "a6d2af83e69374a35f6f9a53db0a497892dfa74ca46d471b0fe07190c9f79c05"],
    ["src/network/address.rs", 262, "02d8f30eefb5fbbbcc9633f9331d7d754acc3368eb7bc6f7d5a009b3aa01fdf0"],
    ["src/network/context.rs", 342, "920d87609f39f162551c98edb8f0a34001238910d6cb55567c340a43b4e01ef1"],
    ["src/network/framing.rs", 5, "9126df299eb259f382711a93d169f94aa5cc15fab8ca1ce025d19fd8182773c6"],
    ["src/network/pool.rs", 174, "dee6eec0802bffa6e3fc3606aa9561ff0687102d7003840a62659761d49e1e89"],
    ["src/network/socket.rs", 482, "cc2ee5f1749077221dad567da8813d597773ee194abab9d234e57b256dd7ed05"],
    ["src/network/tls.rs", 473, "c56e7ecfd98118f8a5b2d6898eaf872b5e404552e5a7627a407044378e92ddfc"],
    ["src/number.rs", 29, "ea9cd2755ffb8ee87f97f147f2db50b6e114889f6d0e05d36db61f9550c8b9ce"],
    ["src/performance/clock.rs", 208, "179da372a799728a607a05a3cb2f87447c6cae2f84894c16b6b0a27e5ac0cd30"],
    ["src/streams/brotli.rs", 79, "c556a4b78ebcba482cc0a4f2d13cd3b26437edf78689165b2f9af47786590f30"],
    ["src/streams/compression.rs", 175, "9ceef822121a846aac808150a487d59f7dcad5f867a931b6e70d949d37d1ac0f"],
    ["src/subscriptions/report.rs", 6, "eae228eae0df6a724f657a199f5e07cab97067155b8858fd3f1de5ed0bb96e8b"],
    ["src/system/errno.rs", 94, "458e8f158dd4eec05c22a3f8bf82185a728cc80cb470672a7e7fc33929f89a17"],
    ["src/text/base64.rs", 56, "8de96f49df8792bb25e389e3941f1da47b5483900aabe25b8070efc81aa4101c"],
    ["src/text/join.rs", 3, "7c7fc92c4b2aeae692b743a4f5e1a9671b313a63cf5a330032937a262d7a456f"],
    ["src/timers.rs", 38, "041d33168037321954f3eae4ab9c631172c9123037f9df26d826d2185d91f8e3"],
    ["src/timers/handles.rs", 78, "432098def9d983c0d5d4c2f8eaa0e6ffc1621aa5229dc5133621ba26e2693ae9"],
    ["src/url/host.rs", 20, "645c367d672ca042a6e981a56670865d0edfea2ba59241c377cc86601d5e6cff"],
    ["src/websocket/frames.rs", 25, "872ac68206be9630da5b42f7275b7defbb0a2f0c947b8a4e30f56ccf44a41be3"],
    ["src/websocket/lifetime.rs", 6, "6cda0cbf4c040fb18aaa43c8ca747dd2759ae8eb0df1ccf8eb55f7fdd62c1d97"],
    ["test/cost/web.rs", 109, "e110f8c3688bcd6706f097cfb66b6e381bffbf5362594432f6c4832ab38ca8b7"],
];

checkNativeFiles(root, approved, remaining);
if (process.argv.includes("--publish")) {
    const folder = process.cwd();
    const prefix = relative(root, folder);
    assert(!prefix.startsWith(".."), "Run from the package being published");
    const { files } = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
    assert(Array.isArray(files) && files.length > 0, "Explicit package contents required");
    const published = files.map(file => {
        assert(/^[a-zA-Z0-9_-][a-zA-Z0-9_.-]*(?:\/[a-zA-Z0-9_.-]+)*$/.test(file)
            && !file.split("/").some(part => part === "." || part === ".."), "Expected an exact package path");
        return join(prefix, file);
    });
    for (const [path] of remaining) {
        assert(!published.some(file => path === file || path.startsWith(file + "/")),
            "Unapproved native file in package " + path);
    }
}

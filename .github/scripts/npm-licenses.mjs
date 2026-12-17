// Fails when an npm package in web/package-lock.json has a license that does not fit an MIT project.
//
//   node .github/scripts/npm-licenses.mjs [path/to/package-lock.json]
//
// It only reads the lockfile, which records the license of every package, so nothing has to be
// installed first, and it needs nothing but Node itself.
import { readFileSync } from "node:fs";

// Keep this list the same as `allow` in deny.toml, which checks the Rust crates.
const allowed = new Set([
    "0BSD",
    "Apache-2.0",
    "Apache-2.0 WITH LLVM-exception",
    "BlueOak-1.0.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSL-1.0",
    "CC0-1.0",
    "CDLA-Permissive-2.0",
    "ISC",
    "MIT",
    "MIT-0",
    "Unicode-3.0",
    "Unlicense",
    "Zlib",
]);

// Packages that may have a license outside that list, and why.
const exceptions = [
    {
        name: /^lightningcss(-.+)?$/,
        license: "MPL-2.0",
        reason: "CSS compiler that Tailwind and Vite run during the build. None of its code ends up in the app.",
    },
];

const lockfile = process.argv[2] ?? new URL("../../web/package-lock.json", import.meta.url);
const { packages } = JSON.parse(readFileSync(lockfile, "utf8"));

const problems = [];
let checked = 0;
for (const [path, entry] of Object.entries(packages)) {
    // "" is the app itself, and a link points to a local folder instead of a package.
    if (path === "" || entry.link) continue;
    checked++;

    // An alias such as "vite": "npm:@voidzero-dev/vite-plus-core" keeps the real name in `name`.
    const name = entry.name ?? path.slice(path.lastIndexOf("node_modules/") + "node_modules/".length);
    const license = entry.license;
    if (typeof license === "string" && fits(license)) continue;
    if (exceptions.some((exception) => exception.name.test(name) && exception.license === license)) continue;

    problems.push(`${path}: ${typeof license === "string" ? license : "no license in package-lock.json"}`);
}

if (problems.length > 0) {
    console.error("These npm packages have a license that does not fit an MIT project:\n");
    for (const problem of problems) console.error(`  ${problem}`);
    console.error("\nReplace the package, or add an exception with a reason to .github/scripts/npm-licenses.mjs.");
    process.exitCode = 1;
} else {
    console.log(`${checked} npm packages checked, every license fits.`);
}

// Whether an SPDX expression such as "(MIT OR Apache-2.0) AND BSD-3-Clause" can be met with
// licenses from the allowed list. Anything it cannot read counts as not allowed.
function fits(expression) {
    const tokens = expression.match(/\(|\)|[^\s()]+/g) ?? [];
    let at = 0;

    // A choice: one side is enough.
    function either() {
        let ok = both();
        while (tokens[at] === "OR") {
            at++;
            const right = both();
            ok = ok || right;
        }
        return ok;
    }

    // A combination: every side must be allowed.
    function both() {
        let ok = single();
        while (tokens[at] === "AND") {
            at++;
            const right = single();
            ok = ok && right;
        }
        return ok;
    }

    function single() {
        const token = tokens[at++];
        if (token === "(") {
            const ok = either();
            if (tokens[at++] !== ")") throw new SyntaxError(`missing ) in ${expression}`);
            return ok;
        }
        if (token === undefined || ["AND", "OR", "WITH", ")"].includes(token)) {
            throw new SyntaxError(`unexpected ${token ?? "end"} in ${expression}`);
        }
        if (tokens[at] === "WITH") {
            const exception = tokens[at + 1];
            at += 2;
            return allowed.has(`${token} WITH ${exception}`);
        }
        return allowed.has(token);
    }

    try {
        return either() && at === tokens.length;
    } catch {
        return false;
    }
}

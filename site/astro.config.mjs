import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "astro/config";
import { unified } from "@astrojs/markdown-remark";
import starlight from "@astrojs/starlight";
import starlightLlmsTxt from "starlight-llms-txt";
import remarkRepoLinks from "./src/plugins/remark-repo-links.mjs";

// rules-management documentation site: Astro + Starlight at the versions the
// organization's style guide pins, with llms.txt and the mif-brand stylesheet.
// Deployed to project Pages at /rules-management. The pages are the repository's
// own docs/ tree, symlinked under src/content/docs (see src/content.config.ts).
// demonstration.md is written by demo/demonstration.mjs, which `just site` runs.
const siteDir = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(siteDir, "..");
const base = "/rules-management";
const githubRepo = "https://github.com/modeled-information-format/rules-management";

export default defineConfig({
  site: "https://mif-spec.dev",
  base,
  // docs/ is symlinked into src/content/docs. Without preserveSymlinks, Vite
  // resolves a symlinked file to its real path under the repository root,
  // where the site's node_modules cannot be found.
  vite: { resolve: { preserveSymlinks: true } },
  markdown: {
    // The pages are written to read correctly on GitHub: links between them
    // end in .md and are relative to the file. This plugin turns each into the
    // route the site serves, and a link to a file outside the site into its
    // GitHub address. See src/plugins/remark-repo-links.mjs.
    processor: unified({
      remarkPlugins: [
        [
          remarkRepoLinks,
          {
            repoRoot,
            contentDir: join(siteDir, "src", "content", "docs"),
            base,
            githubRepo,
          },
        ],
      ],
    }),
  },
  integrations: [
    starlight({
      plugins: [starlightLlmsTxt()],
      title: "rules-management",
      description:
        "Rules and preferences for AI assistants, each one statement in one MIF document, assembled for each project and served over MCP.",
      customCss: ["./src/styles/mif-brand.css"],
      logo: {
        light: "./src/assets/logo-light.svg",
        dark: "./src/assets/logo-dark.svg",
        replacesTitle: true,
      },
      social: [{ icon: "github", label: "GitHub", href: githubRepo }],
      sidebar: [
        { label: "The demonstration", link: "/demonstration/" },
        { label: "Tutorial", items: [{ autogenerate: { directory: "tutorials" } }] },
        { label: "How-to guides", items: [{ autogenerate: { directory: "how-to" } }] },
        { label: "Reference", items: [{ autogenerate: { directory: "reference" } }] },
        { label: "Decisions", items: [{ autogenerate: { directory: "adr" } }] },
        {
          label: "Project",
          items: [
            { label: "The ontology", link: `${githubRepo}/blob/main/ontologies/ai-rules.ontology.yaml` },
            { label: "The specification", link: `${githubRepo}/tree/main/docs/specs/rules-management` },
            { label: "Source on GitHub", link: githubRepo },
          ],
        },
        {
          label: "MIF ecosystem",
          items: [
            { label: "MIF home", link: "https://mif-spec.dev/" },
            { label: "Ecosystem docs", link: "https://mif-spec.dev/docs/" },
            { label: "mif-rs", link: "https://mif-spec.dev/mif-rs/" },
            { label: "mif-retrieval", link: "https://mif-spec.dev/mif-rs/retrieval/" },
            { label: "business-process", link: "https://mif-spec.dev/business-process/" },
            { label: "mif-release", link: "https://mif-spec.dev/mif-release/" },
            { label: "mif-docs", link: "https://mif-spec.dev/mif-docs-plugin/" },
            { label: "Ontology corpus", link: "https://mif-spec.dev/ontologies/" },
            { label: "Plugin marketplace", link: "https://mif-spec.dev/claude-code-plugins/" },
            { label: "Structured MADR", link: "https://smadr.dev/" },
            { label: "Specification (mif-spec.dev)", link: "https://mif-spec.dev/introduction/" },
          ],
        },
      ],
    }),
  ],
});

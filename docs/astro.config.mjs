import { defineConfig } from "astro/config";
import starlight from "@astrojs/starlight";
import react from "@astrojs/react";
import linwoodStarlight from "@linwooddev/starlight-style";
import { satteri } from "@astrojs/markdown-satteri";
import { AstroPWAIntegration } from "@vite-pwa/astro";
import manifest from "./webmanifest.json";

// https://astro.build/config
export default defineConfig({
  site: "https://luna.linwood.dev",
  markdown: {
    processor: satteri({ features: { headingAttributes: true } }),
  },
  integrations: [
    starlight({
      plugins: [linwoodStarlight()],
      editLink: {
        baseUrl: "https://github.com/LinwoodDev/Luna/edit/develop/docs/",
      },
      title: "Linwood Luna",
      description: "Build a searchable asset library and a versioned JSON index from TOML files with Luna, a static registry generator.",
      head: [
        {
          tag: "meta",
          attrs: { property: "og:image", content: "https://luna.linwood.dev/img/logo.png" },
        },
        {
          tag: "meta",
          attrs: { property: "og:image:alt", content: "Linwood Luna logo" },
        },
        { tag: "meta", attrs: { name: "twitter:card", content: "summary" } },
      ],
      customCss: [
        "./src/styles/custom.scss",
      ],
      logo: {
        src: "./public/img/logo.svg",
      },
      favicon: "./favicon.ico",
      social: [
        {icon: "mastodon", label: "Mastodon", href: "https://floss.social/@linwood"},
        {icon: "matrix", label: "Matrix", href: "https://linwood.dev/matrix"},
        {icon: "discord", label: "Discord", href: "https://linwood.dev/discord"},
        {icon: "blueSky", label: "Bluesky", href: "https://bsky.app/profile/linwood.dev"},
        {icon: "github", label: "GitHub", href: "https://github.com/LinwoodDev/Luna"},
      ],
      components: {
        Head: "./src/components/Head.astro",
      },
      sidebar: [
        {
          label: "Guides",
          items: [
            // Each item here is one entry in the navigation menu.
            { label: "Introduction", slug: "docs/v1/intro" },
            { label: "Create a registry", slug: "docs/v1/getting-started" },
            { label: "Registry contributions", slug: "docs/v1/contributing" },
            { label: "API", slug: "docs/v1/api" },
          ],
        },
        {
          label: "Downloads",
          link: "/downloads/",
        },
        {
          label: "Community",
          items: [
            {
              label: "Home",
              link: "/community/",
            },
            {
              label: "Branding",
              link: "/community/branding/",
            },
            {
              label: "Changelog",
              link: "/changelog/",
            },
            {
              label: "Contributing",
              link: "/community/contributing/",
            },
            {
              label: "Code of conduct",
              link: "/community/code-of-conduct/",
            },
            {
              label: "FAQ",
              link: "/community/faq/",
            },
            {
              label: "Versions",
              link: "/community/versions/",
            },
            {
              label: "Nightly builds",
              link: "/community/nightly/",
            },
          ],
        },
      ],
    }),
    AstroPWAIntegration({
      includeManifestIcons: false,
      generateSW: {
        skipWaiting: true,
        clientsClaim: true,
        navigateFallback: "/404",
        ignoreURLParametersMatching: [/./],
        globPatterns: [
          "**/*.{html,js,css,png,svg,json,woff,woff2,pf_fragment,pf_index,pf_meta,pagefind,wasm}",
        ],
      },
      experimental: {
        directoryAndTrailingSlashHandler: true,
      },
      registerType: "autoUpdate",
      manifest,
    }),
    react(),
  ],
});

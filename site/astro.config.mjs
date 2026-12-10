// @ts-check
import casoonPages from '@casoon/pages-theme';
import { defineConfig } from 'astro/config';

// Project page: https://casoon.github.io/zed-godot-enhanced/ — `base` is the GitHub Pages path.
export default defineConfig({
  site: 'https://casoon.github.io/zed-godot-enhanced',
  base: '/zed-godot-enhanced/',
  integrations: [
    casoonPages({
      name: 'zed-godot-enhanced',
      casoon: { path: '/tool-engineering/', label: 'Tool Engineering' },
      description:
        'Zed extension for Godot: GDScript language server, debugging from the Zed Debug UI, and syntax highlighting with outlines for GDScript, GDShader and Godot resource files.',
      tagline: 'Godot support for the Zed editor',
      repo: 'casoon/zed-godot-enhanced',
      branch: 'master',
      // version comes from ../Cargo.toml.
      license: 'MIT',
      showcase: false,
      useCases: false,
      docsGroups: {
        'getting-started': 'Getting started',
        guides: 'Guides',
      },
    }),
  ],
});

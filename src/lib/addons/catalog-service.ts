import type { PluginManifest, ThemeManifest } from "./types";

export interface CatalogItem {
  id: string;
  name: string;
  author: string;
  version: string;
  description: string;
  /** Locale key for `description` when one exists. */
  descriptionKey?: string;
  type: "theme" | "plugin";
  downloads: number;
  rating: number;
  verified: boolean;
  previewUrl?: string;
  manifest: ThemeManifest | PluginManifest;
  content: string; // CSS or JS code bundle
}

export const COMMUNITY_CATALOG: CatalogItem[] = [
  {
    id: "catalog-tokyo-night-glass",
    name: "Tokyo Night Acrylic Glass",
    author: "Enkai",
    version: "1.4.0",
    description:
      "Atmospheric neon night-Tokyo theme with translucent acrylic panel blur.",
    descriptionKey: "addons.tokyoGlassDesc",
    type: "theme",
    downloads: 14200,
    rating: 4.9,
    verified: true,
    manifest: {
      id: "theme-tokyo-night-glass",
      name: "Tokyo Night Acrylic Glass",
      version: "1.4.0",
      author: "Enkai",
      description: "Atmospheric neon night-Tokyo theme",
      descriptionKey: "addons.tokyoGlassDescShort",
      type: "theme",
      entry: `
        [data-active-addon-theme="theme-tokyo-night-glass"] {
          --background: #1a1b26 !important;
          --card: rgba(36, 40, 59, 0.7) !important;
          --popover: rgba(36, 40, 59, 0.85) !important;
          --primary: #7aa2f7 !important;
          --accent: #bb9af7 !important;
        }
        [data-active-addon-theme="theme-tokyo-night-glass"] .surface-material {
          backdrop-filter: blur(var(--theme-blur, 16px)) saturate(180%) !important;
        }
      `,
      settings: [
        {
          key: "blur",
          label: "Background blur (px)",
          labelKey: "addons.blurLabel",
          type: "range",
          min: 0,
          max: 30,
          default: 16,
        },
      ],
    },
    content: `
      [data-active-addon-theme="theme-tokyo-night-glass"] {
        --background: #1a1b26 !important;
        --card: rgba(36, 40, 59, 0.7) !important;
        --popover: rgba(36, 40, 59, 0.85) !important;
        --primary: #7aa2f7 !important;
        --accent: #bb9af7 !important;
      }
      [data-active-addon-theme="theme-tokyo-night-glass"] .surface-material {
        backdrop-filter: blur(var(--theme-blur, 16px)) saturate(180%) !important;
      }
    `,
  },
  {
    id: "catalog-nordic-frost",
    name: "Nordic Frost Ultra",
    author: "ArcticCode",
    version: "2.1.0",
    description: "Cold northern palette with crisp lines and icy accents.",
    descriptionKey: "addons.iceDesc",
    type: "theme",
    downloads: 8900,
    rating: 4.8,
    verified: true,
    manifest: {
      id: "theme-nordic-frost",
      name: "Nordic Frost Ultra",
      version: "2.1.0",
      author: "ArcticCode",
      description: "Ice palette for maximum focus",
      descriptionKey: "addons.iceDescShort",
      type: "theme",
      entry: `
        [data-active-addon-theme="theme-nordic-frost"] {
          --background: #2e3440 !important;
          --card: #3b4252 !important;
          --primary: #88c0d0 !important;
          --secondary: #81a1c1 !important;
        }
      `,
    },
    content: `
      [data-active-addon-theme="theme-nordic-frost"] {
        --background: #2e3440 !important;
        --card: #3b4252 !important;
        --primary: #88c0d0 !important;
        --secondary: #81a1c1 !important;
      }
    `,
  },
  {
    id: "catalog-activity-tracker",
    name: "Profile Activity Watcher",
    author: "NullFrameLabs",
    version: "1.1.0",
    description:
      "Plugin that tracks how long profiles stay active and pops up session notifications.",
    descriptionKey: "addons.watcherDesc",
    type: "plugin",
    downloads: 6300,
    rating: 4.7,
    verified: true,
    manifest: {
      id: "plugin-activity-watcher",
      name: "Profile Activity Watcher",
      version: "1.1.0",
      author: "NullFrameLabs",
      description: "Profile duration monitoring",
      descriptionKey: "addons.watcherDescShort",
      type: "plugin",
      entry: `
        return {
          onLoad: function(ctx) {
            ctx.logger.info("Activity Watcher ready");
          },
          onEnable: function(ctx) {
            ctx.ui.showToast({
              title: "Activity Watcher started",
              description: "Profile monitoring enabled",
              variant: "default"
            });
          },
          onDisable: function(ctx) {
            ctx.logger.info("Activity Watcher stopped");
          }
        };
      `,
      permissions: [
        {
          id: "ui:toast",
          description: "Shows activity status notifications",
          descriptionKey: "addons.watcherPermToastDesc",
        },
        {
          id: "storage:local",
          description: "Saves session duration statistics",
          descriptionKey: "addons.watcherPermStorageDesc",
        },
      ],
    },
    content: `
      return {
        onLoad: function(ctx) {
          ctx.logger.info("Activity Watcher ready");
        },
        onEnable: function(ctx) {
          ctx.ui.showToast({
            title: "Activity Watcher started",
            description: "Profile monitoring enabled",
            variant: "default"
          });
        },
        onDisable: function(ctx) {
          ctx.logger.info("Activity Watcher stopped");
        }
      };
    `,
  },
];

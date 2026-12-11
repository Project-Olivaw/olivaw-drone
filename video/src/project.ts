/** What this video is about: names, links, thumbnail words, the parts card, the YouTube text. */
import { Project } from "./kit/types";

export const PROJECT: Project = {
  slug: "olivaw-drone",
  name: "Olivaw Drone",
  titleLines: ["Olivaw", "Drone"],
  kicker: "Own flight controller in Rust",
  author: "Juan Manuel Young Hoyos",
  handle: "@Youngermaster",
  org: "Project Olivaw",
  repo: "github.com/Project-Olivaw/olivaw-drone",
  links: [
    { what: "Firmware, simulator, CAD, manual", url: "github.com/Project-Olivaw/olivaw-drone" },
    { what: "The design the kit clones", url: "github.com/espressif/esp-drone" },
  ],
  hero: "hero",
  map: "map",
  thumb: { lines: ["MY OWN", "FLIGHT", "CONTROLLER"], badge: "ESP32-S3 + Rust" },
  parts: {
    items: [
      ["part-kit", "1", "drone kit"],
      ["part-battery", "1", "1S LiPo"],
      ["part-guard", "1", "printed cage"],
      ["part-rig_cradle", "1", "printed rig"],
      ["part-brg_623", "2", "623ZZ"],
      ["part-strap", "1", "strap"],
    ],
    footer: "ESP-Drone clone kit, sold without battery · 7 M3 screws, 7 inserts · full list in the manual",
  },
  youtube: {
    titles: [
      "I wrote my own flight controller in Rust. It has to pass this rig before it flies",
      "Olivaw Drone: ESP32-S3 quadcopter kit, own firmware, tethered test rig",
      "ESP32-S3 drone flight controller in Rust (ESP-Drone kit, PID, Mahony filter, test rig)",
    ],
    about:
      "A small ESP32-S3 quadcopter kit, first flown with the stock firmware, then with a flight controller written from scratch in Rust. " +
      "The controller was designed on a model, tested against a simulator, and meets the real drone on a printed one-axis rig before it is allowed to fly free.",
    partsLine: "Parts: ESP-Drone clone kit (ESP32-S3, MPU-6050, four 7 mm brushed motors), 1S LiPo 300 to 380 mAh, two 623ZZ bearings, M3 screws and inserts, PETG and TPU.",
    tags: "drone, quadcopter, ESP32-S3, ESP-Drone, flight controller, Rust, embedded Rust, PID, Mahony filter, 3D printing, test rig, robotics",
  },
};

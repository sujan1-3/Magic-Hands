// Only generated files are changed. Re-running this after Android init is safe.
import { cpSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const android = "apps/desktop/gen/android";
const wrapper = join(android, "gradle/wrapper/gradle-wrapper.properties");
const source = readFileSync(wrapper, "utf8");
if (!source.includes("gradle-9.9.2-bin.zip")) {
  throw new Error(
    "Review the new Gradle distribution and update the checksum in the Android ADR.",
  );
}
const settings = source
  .split(/\r?\n/)
  .filter((line) => line && !/^(distributionSha256Sum|networkTimeout)=/.test(line));
settings.push(
  "distributionSha256Sum=971fcd7150ca4ba04852c0b2ca0d2d0ab9468e14b03473eab19528809914c76b",
  "networkTimeout=120000",
  "",
);
writeFileSync(wrapper, settings.join("\n"));
cpSync("apps/desktop/gen/preview-icons/android", join(android, "app/src/main/res"), {
  recursive: true,
});

const kotlin = join(android, "app/src/main/java/dev/magichands/preview/VaultPlugin.kt");
cpSync("apps/android/VaultPlugin.kt", kotlin);
const manifest = join(android, "app/src/main/AndroidManifest.xml");
const xml = readFileSync(manifest, "utf8");
if (!xml.includes("android:allowBackup=")) {
  writeFileSync(
    manifest,
    xml.replace("<application", '<application android:allowBackup="false"'),
  );
}

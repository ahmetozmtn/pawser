import { act, useState } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, vi } from "vitest";
import {
  createSettingsI18n, LanguagePicker, LanguageProvider, resolveLanguage,
  type LanguagePreference,
} from "./i18n";

it.each([
  ["system", "tr_TR.UTF-8", "tr"],
  ["system", "TR-tr", "tr"],
  ["en", "tr-TR", "en"],
  ["tr", "en-US", "tr"],
  ["system", "de-DE", "en"],
  ["system", "", "en"],
  ["unknown", "tr", "en"],
])("resolves %s on %s to %s", (preference, system, expected) => {
  expect(resolveLanguage(preference, system)).toBe(expected);
});

it("falls back per message and supports right-to-left languages", () => {
  const i18n = createSettingsI18n("tr");
  expect(i18n.t("system")).toBe("Sistem dilini kullan");
  expect(i18n.dir("ar")).toBe("rtl");
  i18n.removeResourceBundle("tr", "translation");
  expect(i18n.t("system")).toBe("Use system language");
  expect(createSettingsI18n("tr").t("system")).toBe("Sistem dilini kullan");
});

it("switches languages live and can resume following the system", () => {
  function Settings() {
    const [preference, setPreference] = useState<LanguagePreference>("system");
    return (
      <LanguageProvider preference={preference} systemLocale="tr-TR">
        <LanguagePicker preference={preference} onChange={setPreference} />
      </LanguageProvider>
    );
  }

  vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
  const container = document.createElement("div");
  const root = createRoot(container);
  try {
    act(() => root.render(<Settings />));
    const select = container.querySelector("select")!;
    expect(select.value).toBe("system");
    expect(container.textContent).toContain("Dil");
    expect(document.documentElement.lang).toBe("tr");
    expect(document.documentElement.dir).toBe("ltr");
    for (const [value, language, label] of [
      ["en", "en", "Use system language"],
      ["tr", "tr", "Sistem dilini kullan"],
      ["system", "tr", "Sistem dilini kullan"],
    ]) {
      act(() => {
        select.value = value;
        select.dispatchEvent(new Event("change", { bubbles: true }));
      });
      expect(select.value).toBe(value);
      expect(document.documentElement.lang).toBe(language);
      expect(container.textContent).toContain(label);
    }
  } finally {
    act(() => root.unmount());
    vi.unstubAllGlobals();
  }
});

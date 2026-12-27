import { createInstance } from "i18next";
import { useLayoutEffect, useMemo, type ReactNode } from "react";
import { I18nextProvider, useTranslation } from "react-i18next";
import en from "../../../locales/en/settings.json";
import tr from "../../../locales/tr/settings.json";

const resources = { en: { translation: en }, tr: { translation: tr } };
type Language = keyof typeof resources;
export type LanguagePreference = "system" | Language;

export function resolveLanguage(preference: string, systemLocale: string): Language {
  const locale = preference === "system" ? systemLocale : preference;
  const code = locale.trim().split(/[-_.@]/, 1)[0].toLowerCase();
  return Object.hasOwn(resources, code) ? code as Language : "en";
}

export function createSettingsI18n(language: Language) {
  const i18n = createInstance();
  // Bundled resources allow synchronous initialization without a network request.
  void i18n.init({
    resources: structuredClone(resources),
    lng: language,
    fallbackLng: "en",
    returnEmptyString: false,
    initAsync: false,
    interpolation: { escapeValue: false },
  });
  return i18n;
}

type ProviderProps = {
  preference: LanguagePreference;
  systemLocale?: string;
  children: ReactNode;
};

export function LanguageProvider({
  preference, systemLocale = navigator.language, children,
}: ProviderProps) {
  const language = resolveLanguage(preference, systemLocale);
  const i18n = useMemo(() => createSettingsI18n(language), [language]);

  useLayoutEffect(() => {
    const root = document.documentElement;
    const { lang, dir } = root;
    root.lang = language;
    root.dir = i18n.dir(language);
    return () => {
      root.lang = lang;
      root.dir = dir;
    };
  }, [i18n, language]);

  return <I18nextProvider i18n={i18n}>{children}</I18nextProvider>;
}

type PickerProps = {
  preference: LanguagePreference;
  onChange: (value: LanguagePreference) => void;
};

export function LanguagePicker({ preference, onChange }: PickerProps) {
  const { t } = useTranslation();
  return (
    <label>
      {t("language")}
      <select
        value={preference}
        onChange={(event) => onChange(event.currentTarget.value as LanguagePreference)}
      >
        <option value="system">{t("system")}</option>
        {Object.entries(resources).map(([code, resource]) => (
          <option key={code} value={code} lang={code} dir="auto">
            {resource.translation.nativeName}
          </option>
        ))}
      </select>
    </label>
  );
}

import React, { useState } from "react";
import { lookup } from "../generated/messages.mjs";

export default function ReactPanel() {
  const [locale, setLocale] = useState("en");
  const [count, setCount] = useState(0);
  const t = (id) => lookup(locale, id);
  return (
    <div>
      <h2>React</h2>
      <label>Language
        <select value={locale} onChange={(event) => setLocale(event.target.value)}>
          <option value="en">English</option>
          <option value="fr">Français</option>
          <option value="fr-CA">Français (Canada)</option>
          <option value="de">Deutsch (fallback)</option>
        </select>
      </label>
      <h3>{t("app.title")}</h3>
      <button type="button" data-command="file.save" onClick={() => setCount(count + 1)}>{t("file.save")}</button>
      <p role="status">{t("status.saved").replace("{name}", () => "test <image>")}</p>
      <output aria-label="Save count">{count}</output>
    </div>
  );
}

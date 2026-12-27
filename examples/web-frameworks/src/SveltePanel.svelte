<script>
  import { lookup } from "../generated/messages.mjs";

  let locale = $state("en");
  let count = $state(0);
  let title = $derived(lookup(locale, "app.title"));
  let save = $derived(lookup(locale, "file.save"));
  let status = $derived(lookup(locale, "status.saved").replace("{name}", () => "test <image>"));
</script>

<div>
  <h2>Svelte</h2>
  <label>Language
    <select bind:value={locale}>
      <option value="en">English</option>
      <option value="fr">Français</option>
      <option value="fr-CA">Français (Canada)</option>
      <option value="de">Deutsch (fallback)</option>
    </select>
  </label>
  <h3>{title}</h3>
  <button type="button" data-command="file.save" onclick={() => count += 1}>{save}</button>
  <p role="status">{status}</p>
  <output aria-label="Save count">{count}</output>
</div>

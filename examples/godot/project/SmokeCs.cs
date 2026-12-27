using Godot;
using System;

public partial class SmokeCs : Node
{
    private int failures;
    private int assertions;

    private void Check(string label, string actual, string expected)
    {
        assertions++;
        if (actual == expected) return;
        failures++;
        GD.PushError($"{label}: expected '{expected}', got '{actual}'");
    }

    public override void _Ready()
    {
        var caption = GetNode<Label>("Caption");
        foreach (string language in new[] { "en", "fr", "fr_CA", "zh_Hant_TW" })
        {
            var translation = GD.Load<Translation>($"res://messages.{language}.translation");
            if (translation != null)
                TranslationServer.AddTranslation(translation);
            if (Array.IndexOf(TranslationServer.GetLoadedLocales(), language) < 0)
            {
                failures++;
                GD.PushError("Missing imported language: " + language);
            }
        }
        TranslationServer.SetLocale("en");
        Check("English source", Tr("menu.save"), "Save");
        TranslationServer.SetLocale("fr");
        caption.Text = Tr("menu.save");
        Check("French caption", caption.Text, "Enregistrer");
        Check("Named placeholder",
            Tr("status.named").ToString().Replace("{name}", "Émilie", StringComparison.Ordinal),
            "Émilie enregistré");
        Check("Literal backslash/comma/quote", Tr("format.literal"), "Chemin C:\\new\\test, \"prêt\"");
        Check("Multiline", Tr("format.multiline"), "Première ligne\nDeuxième ligne");
        Check("Source fallback", Tr("fallback.only"), "Original English only");
        TranslationServer.SetLocale("fr_CA");
        Check("Regional override", Tr("menu.save"), "Sauvegarder");
        Check("Exported parent fallback", Tr("status.named"), "{name} enregistré");
        TranslationServer.SetLocale("zh_Hant_TW");
        Check("Script-country locale", Tr("menu.save"), "儲存");
        TranslationServer.SetLocale("de");
        Check("Configured fallback", Tr("menu.save"), "Save");
        Check("Unknown Godot key", Tr("not.a.key"), "not.a.key");
        TranslationServer.SetLocale("fr");
        Check("Switch back", Tr("menu.save"), "Enregistrer");
        if (failures == 0)
            GD.Print($"ANAGOGE_CSHARP_PASS {assertions}");
        GetTree().Quit(failures == 0 ? 0 : 1);
    }
}

extends Node

var failures := 0
var assertions := 0

func check(label: String, got: String, expected: String) -> void:
	assertions += 1
	if got != expected:
		failures += 1
		push_error("%s: expected %s, got %s" % [label, expected.c_escape(), got.c_escape()])

func _ready() -> void:
	# This tests translated text assigned to a real Godot Control using ordinary tr().
	var caption: Label = $Caption
	for language in ["en", "fr", "fr_CA", "zh_Hant_TW"]:
		var translation := load("res://messages.%s.translation" % language) as Translation
		if translation != null:
			TranslationServer.add_translation(translation)
		if not TranslationServer.get_loaded_locales().has(language):
			failures += 1
			push_error("Missing imported language: " + language)
	TranslationServer.set_locale("en")
	check("English source", tr("menu.save"), "Save")
	TranslationServer.set_locale("fr")
	caption.text = tr("menu.save")
	check("French caption", caption.text, "Enregistrer")
	check("Named placeholder", tr("status.named").format({"name": "Émilie"}), "Émilie enregistré")
	check("Literal backslash/comma/quote", tr("format.literal"), "Chemin C:\\new\\test, \"prêt\"")
	check("Multiline", tr("format.multiline"), "Première ligne\nDeuxième ligne")
	check("Source fallback", tr("fallback.only"), "Original English only")
	TranslationServer.set_locale("fr_CA")
	check("Regional override", tr("menu.save"), "Sauvegarder")
	check("Exported parent fallback", tr("status.named"), "{name} enregistré")
	TranslationServer.set_locale("zh_Hant_TW")
	check("Script-country locale", tr("menu.save"), "儲存")
	TranslationServer.set_locale("de")
	check("Configured fallback", tr("menu.save"), "Save")
	check("Unknown Godot key", tr("not.a.key"), "not.a.key")
	TranslationServer.set_locale("fr")
	check("Switch back", tr("menu.save"), "Enregistrer")
	if failures == 0:
		print("ANAGOGE_GDSCRIPT_PASS ", assertions)
	get_tree().quit(0 if failures == 0 else 1)

import React from "react";
import { createRoot } from "react-dom/client";
import { mount } from "svelte";
import ReactPanel from "./ReactPanel.jsx";
import SveltePanel from "./SveltePanel.svelte";

createRoot(document.getElementById("react")).render(<ReactPanel />);
mount(SveltePanel, { target: document.getElementById("svelte") });

import { createApp } from "vue";
import App from "./App.vue";
import router from "./router";
import "./style.css";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

const app = createApp(App);
app.use(router);
app.mount("#app");

// Show window when the frontend is fully ready to prevent blank/white screen flashing
getCurrentWebviewWindow().show().catch((err) => {
  console.error("Failed to show window:", err);
});

//i use nocheck to prune a error which prevents tauri build from building a .msi file
//@ts-nocheck
import { createApp } from "vue";
//Main App which handles routing to the Home page
import App from "./App.vue";
//Buefy is ui library which is used in the project
import Buefy from 'buefy';
import 'buefy/dist/buefy.css';
import router from './router/index.js';
createApp(App).use(router).use(Buefy).mount("#app");
import Vue from "vue";
import { createApp } from "vue";
import App from "./App.vue";
import Buefy from 'buefy';
import 'buefy/dist/buefy.css';
import router from './router/index.js';
createApp(App).use(router).use(Buefy).mount("#app");
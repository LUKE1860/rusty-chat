//Used for handling routes in the webapp
import Home from "../components/Home.vue"; //imports home page
import CreateAccount from '../components/CreateAccount.vue'; //imports create_account page
import MainPage from '../components/MainPage.vue'; //imports main_page page
import {createRouter,createWebHistory} from 'vue-router'; //imports createRouter and createWebHistory
const routes=[
    {path:'/',name:'HomePage',component:Home}, //route for login page which is handled by Home.vue
    {path:'/create', name:'CreateAccountPage',component:CreateAccount}, //route for account creation which is handled by CreateAccount.vue FINISHED AT THIS STAGE
    {path:"/main", name:"MainPage",component:MainPage} //route for main page for messages etc !!! NOT FINISHED
];
//router which is exported to the main.ts
const router=createRouter({
    history:createWebHistory(),
    routes
});
export default router;
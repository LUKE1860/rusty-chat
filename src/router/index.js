//Used for handling routes in the webapp
import Home from "../components/Home.vue"; //imports home page
import CreateAccount from '../components/CreateAccount.vue';
import MainPage from '../components/MainPage.vue';
import {createRouter,createWebHistory} from 'vue-router';
const routes=[
    {path:'/',name:'HomePage',component:Home},
    {path:'/create', name:'CreateAccountPage',component:CreateAccount}, //route for account creation which is handled by CreateAccount.vue
    {path:"/main", name:"MainPage",component:MainPage}
];
const router=createRouter({
    history:createWebHistory(),
    routes
});
export default router;
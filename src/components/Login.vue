<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { BField, BInput,BButton} from "buefy";
import LoginInfo from './LoginInfo.vue';
import { defineComponent } from "vue";
async function create_mail(name:string,password:string){
await invoke("user_creation",{name:name,password:password});
}

</script>
<template>
<LoginInfo @info="receiveEmit"/>
<div class="buttons are-small">
<b-button type="is-primary" label="Log in" @click="check_login(name,password)"></b-button>
<b-button type="is-primary" label="Create a email" @click="$router.push('create')"></b-button>
</div>
</template>

<script lang="ts">
import { defineComponent } from "vue";
import { BButton } from "buefy";

export default defineComponent({
    components: { BButton },
    data(){
        return{
            name:null,
            password:null,
        };
    },
    methods: {
        receiveEmit(name:string,password:string){
        this.name=name;
        this.password=password
        },
        async user_exists(name:string){
        try{
          const isUser:boolean=await invoke("if_user_exists",{name:name});
          if (isUser===true){
            this.$buefy.dialog.alert("Account already exists");
            return;
        }
       else{

      }
        }
        catch(error){
        }
        },
        async check_login(name:string,password:string){
          try{
          const isLogin:boolean=await invoke("user_login",{name:name,password:password});
            if(isLogin == true){

            }
            else{
              this.$buefy.dialog.alert("Your email or password is invalid");
            }
          }
          catch(error){

          }
        }
      },
    });
</script>
<style scoped>
.buttons{
  position:relative;
  left:25%;
  bottom:-10px;

}
</style>

<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import {BButton} from "buefy";
import { defineComponent,ref,computed,watch} from "vue";
import router from "../router";
import { useForm } from 'vee-validate';
const {defineField}=useForm({
});
const [name,nameAttrs]=defineField('name',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [password,passwordAttrs]=defineField('password',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const isName=ref(false);
const name_value=computed<boolean>(()=>{
  return isName.value;
})

watch(name,async (newName:string|undefined)=>{
const corrected_name=newName ?? "";
if(corrected_name.length == 0){
  isName.value=true;
}
isName.value=false;
})
const isPassword=ref(false);
const password_value=computed<boolean>(()=>{
  return isPassword.value;
})
watch(password,async (newPassword:string|undefined)=>{
const corrected_password=newPassword ?? "";
if (corrected_password.length == 0){
  isPassword.value=true;
}
isPassword.value=false;
})

</script>
<template>
 <b-field 
     label="E-mail"
     horizontal
     type="is-info"
     :message="[name_value ? 'Fill the email field' :'']"
   >
   <b-input
   type="mail"
   v-model="name"
   placeholder="E-mail"
   v-bind="nameAttrs"
   :message="[password_value ? 'Fill the password field':'']"
   >
   </b-input>
   </b-field>
   <b-field 
     label="Password"
     horizontal
     type="is-info"
   >
   <b-input
   type="password"
   v-model="password"
   placeholder="Password"
   v-bind="passwordAttrs"
   >
   </b-input>
   </b-field>
<div class="buttons are-small">
<b-button type="is-primary" label="Log in" @click="check_user_login(name,password)"></b-button>
<b-button type="is-primary" tag="router-link" to="/create" label="Create a email"></b-button>
</div>
</template>

<script lang="ts">

export default defineComponent({
    components: { BButton },
    data(){
        return{
            name:new String(),
            password:new String(),
        };
    },
    methods: {
       async check_user_login(name:string|undefined,password:string|undefined){
        const isLogin=await invoke("user_login",{name:name,password:password}).
        then((_:any)=>{
          this.$router.push("/main");
        })
        .catch((error)=>{
          this.$buefy.notification.open(error);
        });
       },
        }
      });
</script>
<style scoped>
.buttons{
  position:relative;
  left:25%;
  bottom:-10px;

}
</style>
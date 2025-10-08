
<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core"; //invoke for running a function from rust on the frontend
import {BButton} from "buefy"; // UI component
import { defineComponent,ref,computed,watch} from "vue"; //defining components and validation fields
import { useForm } from 'vee-validate'; // validation fields
//creates a function which allows for creation of fields
const {defineField}=useForm({
});
//name field
const [name,nameAttrs]=defineField('name',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//password field
const [password,passwordAttrs]=defineField('password',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//validation field for filled name field
const isNameFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const name_filled=computed<boolean>(()=>{
  return isNameFilled.value;
})
//validation field for filled password field
const isPasswordFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const password_filled=computed<boolean>(()=>{
  return isNameFilled.value;
})
watch(name,async (newName:string|undefined)=>{
const corrected_name=newName ?? "";
if(corrected_name.length == 0){
  isNameFilled.value=true;
}
isNameFilled.value=false;
})
watch(password,async (newPassword:string|undefined)=>{
const corrected_password=newPassword ?? "";
if (corrected_password.length == 0){
  isPasswordFilled.value=true;
}
isPasswordFilled.value=false;
})

</script>
<template>
<!--Buefy Field tied to validation of the email field-->
<b-field 
    label="E-mail"
    horizontal
    type="is-info"
    :message="name_filled ? 'Fill the email field' :''"
>
<!--Buefy Input tied to mail-->
<b-input
    type="mail"
    v-model="name"
    placeholder="E-mail"
    v-bind="nameAttrs"
>
</b-input>
</b-field>
<!--Buefy Field tied to handling validation of the password field-->
<b-field 
    label="Password"
    horizontal
    type="is-info"
    :message="password_filled ? 'Fill the password field':''"
>
<!-- Buefy Input tied to password-->
<b-input
    type="password"
    v-model="password"
    placeholder="Password"
    v-bind="passwordAttrs"
>
</b-input>
</b-field>
<!-- Buttons on the bottom of the menu which: 1: lets you login into webapp, 2:Create an account  -->
<div class="buttons are-small">
<b-button type="is-primary" label="Log in" @click="check_user_login(name,password)"></b-button>
<b-button type="is-primary" tag="router-link" to="/create" label="Create an account"></b-button>
</div>
</template>

<script lang="ts">
//
export default defineComponent({
    components: { BButton },
    data(){
        return{
            name:new String(), //value of the name field
            password:new String(),//value of the name field
        }; 
    },
    methods: {
      //checks if the user can login in into the web-app
       async check_user_login(name:string|undefined,password:string|undefined){
        const isLogin=await invoke("user_login",{name:name,password:password}).
        //if the result is Ok(()) proceeds to the main page
        then((_:any)=>{
          this.$router.push("/main");
        })
        // if the result is Err() brings up error as a dialog
        .catch((error)=>{
          this.$buefy.dialog.alert(error.toString());
        });
       },
        }
      });
</script>
<!--Add style to the buttons-->
<style scoped>
.buttons{
  position:relative;
  left:25%;
  bottom:-10px;

}
</style>
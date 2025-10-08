<script setup lang="ts">
import {BField, BSelect, BSteps,BDatepicker} from "buefy"; // UI components
import { useForm } from 'vee-validate';//used for validation
import { invoke } from "@tauri-apps/api/core"; // used for invoking rust function at the frontend
import {watch,ref,computed} from 'vue'; //used for validating fields
//Validation value for filled name field
const isNameFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const name_filled=computed<boolean>(()=>{
    return isNameFilled.value;
})
//Validation value for filled email field
const isEmailFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const email_filled=computed<boolean>(()=>{
return isEmailFilled.value;
});
//Validation value for registered email field
const isEmailRegistered=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const email_registered=computed<boolean>(()=>{
return isEmailRegistered.value;
});
//Validation value for filled date field
const isDateFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const date_filled=computed<boolean>(()=>{
    return isDateFilled.value;
})
//Validation value for filled country field
const isCountryFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const country_filled=computed<boolean>(()=>{
    return isCountryFilled.value;
})
//Validation value for filled password field
const isPasswordFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const password_filled=computed<boolean>(()=>{
    return isPasswordFilled.value;
})
//Validation value for filled user field
const isUserFilled=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const user_filled=computed<boolean>(()=>{
    return isUserFilled.value;
})
//Validation value for registered user field
const isUserRegistered=ref(false);
//we use computed so we can easily return the value of the ref which is synchronized with it
const user_registered=computed<boolean>(()=>{
    return isUserRegistered.value;
})
//defines fields which we use with validation
const {defineField}=useForm({
});
//defines name field
const [name,nameAttrs]=defineField('name',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//defines date field
const [date,dateAttrs]=defineField('date',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//defines country field
const [country,countryAttrs]=defineField('country',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//defines user field
const [user,userAttrs] = defineField('user',{
    validateOnModelUpdate:false,
    validateOnChange:true,
});
//defines email field
const[email,emailAttrs]=defineField('email',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//defines password field
const [password,passwordAttrs]=defineField('password',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//watch for when name changes value
watch(name, async (newName:string|undefined)=>{
//we handle the case of the value becoming null by converting it into a empty string
const corrected_name:string=newName ?? "";
//we check through rust function from the backend if the field is valid or not, the return type is string
const check_name:string=await invoke("check_name_validity",{name:corrected_name});
//we  use switch to check what string was returned from the function and change values of validation fields
switch (check_name){
    case "Field is valid":{
        isNameFilled.value=false;
        break;
    }
    case "Fill the field":{
        isNameFilled.value=true;
        break;
    }
    default:{
        break;
    }
}
})
//watch for when user changes value
watch(user,async (newUser:string|undefined)=>{
//we handle the case of the value becoming null by converting it into a empty string
const corrected_user=newUser ?? "";
//we check through rust function from the backend if the field is valid or not, the return type is string
const check_user:string=await invoke("check_user_validity",{user:corrected_user});
//we  use switch to check what string was returned from the function and change values of validation fields
switch (check_user){
    case "Fill the field":{
        isUserRegistered.value=false;
        isUserFilled.value=true;
        break;
    }
    case "This username is not in use":{
        isUserFilled.value=false;
        isUserRegistered.value=false;
        break;
    }
    case "This username is already in use":{
        isUserFilled.value=false;
        isUserRegistered.value=true;
        break;
    }
}
})
//watch for when email changes value
watch(email,async(newEmail:string|undefined)=>{
//we handle the case of the value becoming null by converting it into a empty string
const corrected_email:string=newEmail ?? "";
//we check through rust function from the backend if the field is valid or not, the return type is string
const check_email:string=await invoke("check_email_validity",{email:corrected_email});
//we  use switch to check what string was returned from the function and change values of validation fields
switch (check_email){
    case "Fill the field":{
        isEmailFilled.value=true;
        isEmailRegistered.value=false;
        break;
    }
    case "This email is not in use":{
        isEmailRegistered.value=false;
        isEmailFilled.value=false;
        break;
    }
    case "This email is already in use":{
        isEmailRegistered.value=false;
        isEmailFilled.value=true;
        break;
    }
    default:{
        break;
    }
}
})
//watch for when password changes value
watch(password, async (newPassword:string|undefined)=>{
//we handle the case of the value becoming null by converting it into a empty string
const corrected_password=newPassword ?? "";
//we check through rust function from the backend if the field is valid or not, the return type is string
const checked_password=await invoke("check_password_validation",{password:corrected_password});
//we  use switch to check what string was returned from the function and change values of validation fields
switch (checked_password){
    case "Field is valid":{
        isPasswordFilled.value=false;
        break;
    }
    case "Fill the field":{
        isPasswordFilled.value=true;
        break;
    }
}
})
</script>
<template>
<section>
<div class="main">

        <b-steps :vertical="false" >
            <b-step-item step="1" label="Personal Info" :clickable="true" :animated="true">          
<b-field 
     label="Name"
     type="is-info"
    :message="name_filled ? 'Fill the name field':''"
   >
   <b-input
   type="text"
   v-model="name"
   v-bind="nameAttrs"
   placeholder="Name"
   >
</b-input>
</b-field>
   <!--Switch the icon of calendar-->
   <b-field label="Date of birth" type="is-info" 
   :message="date_filled ? 'Fill the  date field':''"
    >
            <b-datepicker
                v-model="date"
                v-bind="dateAttrs"
                placeholder="Choose the date of birth"
            >

            </b-datepicker>
        </b-field>
        <b-field label="Country" type="is-info" :message="country_value ? 'Fill the country field':''"
        >
            <b-select placeholder="Choose a country" v-model="country" v-bind="countryAttrs" required>
                <option
                    v-for="name in countries"
                >
                    {{name.name}} {{name.code}}
                </option>
            </b-select>
        </b-field>
            </b-step-item>
            <b-step-item step="2" label="Account" :clickable="true" :animated="true">
                <b-field
            label="Username"
            type="is-info"
            :message="[
                     user_filled  ? 'Fill the user field' : '',                        
                     user_registered ? 'User is alredy registered':'',
                    ]"
            >
            <b-input v-model="user" 
            v-bind="userAttrs"
            >
        </b-input>
    </b-field>
                <b-field 
                    label="E-mail"
                    type="is-info"
                    :message="[
                    email_filled ? 'Fill the email field':'',                        
                    email_registered ? 'Email is alredy registered':'',
                    ]"
                >
                    <b-input
                    type="mail"
                    v-model="email"
                    v-bind="emailAttrs"
                    placeholder="E-mail"

                    >
                    </b-input>
                    
                </b-field>
                <b-field 
                    label="Password"
                    type="is-info"
                    :message="[
                    password_filled ? 'Fill the password field':'',                        
                ]"
                >
                    <b-input
                    type="text"
                    v-model="password"
                    v-bind="passwordAttrs"
                    placeholder="Password"
                    required

                    >
                    </b-input>
                </b-field>
            </b-step-item>
            <b-button type="submit" @click="submit_creation(user,password,email,date,country,name)">Submit</b-button>
</b-steps>
<b-button tag="router-link" to="/" type="is-info">
Go back
</b-button>
</div>
</section>

</template>
<script lang="ts">
import { defineComponent } from "vue"; //allows us to define a component from which we can observe or change values on the frontend
import {  BStepItem,BButton,BInput} from "buefy";//UI components we are using
import countries from "../assets/countries.json";
export default defineComponent({

    components: {
        BField,
        BInput,
        BDatepicker,
    },
        data() {
            return {
                name:new String(), //value of the name field
                date:new Date() as Date | null, //Date can be null
                user:new String(),// value of the user field
                email:new String(),// value of the email field
                country:new String(),//value of the country field
                password:new String(),//value of the password field
            }
        },
    methods:{
    //this function handles submission of data from the fields in the create_account page
    //if any of these fields are empty or email or username are already registered, then the submission will be canceled 
    async submit_creation(username:string|undefined,password:string|undefined,email:string|undefined,birthday:Date|null,country:string|undefined,name:string|undefined){
        //list of corrected fields which enable us to easily check if the fields are empty or not
        const corrected_username=username ?? "";
        const corrected_password=password ?? "";
        const corrected_email:string=email ?? "";
        const corrected_birthday:Date=birthday ?? new Date("");
        const corrected_country=country ?? "";
        const corrected_name:string=name ?? "";
        //rewrite this later
        if (corrected_birthday.toString().length == 0){
            isDateFilled.value=true;
        }
        //also this
        else if (corrected_country.length == 0){
            isCountryFilled.value=true;
        }
        await invoke("verify_data",{password: corrected_password,birthday:corrected_birthday.toString(),country:corrected_country,name:corrected_name}).then(async (_:any)=>{
            isDateFilled.value=false;
            isCountryFilled.value=false;
            await invoke("if_verified",{email:corrected_email,username:username}).then(async (_:any)=>{
            await invoke("create_new_account",{username:corrected_username,password:corrected_password,email:corrected_email,birthday:corrected_birthday.toString(),country:corrected_country,name:corrected_name});
            this.$router.push("/")
        }).catch((error)=>{
            this.$buefy.dialog.alert(error.toString());
        });
    }).catch((error)=>{
    this.$buefy.dialog.alert(error.toString());
    });
}
},
})
</script>
<style>
.wrap {
  height: 200px;
  width: 200px;
  border: 1px solid #aaa;
  margin: 10px;
  display: flex;
}
.control{
    text-align: center;
}
.wrap span {
  align-self: flex-end;
}
</style>
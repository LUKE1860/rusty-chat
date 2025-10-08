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
//we use switch to check what string was returned from the function and change values of validation fields
switch (check_name){
    case "Field is valid":{
        //if its valid we turn off the message corresponding to the field
        isNameFilled.value=false;
        break;
    }
    case "Fill the field":{
        //if its invalid we turn on the message corresponding to the field
        isNameFilled.value=true;
        break;
    }
    default:{
        break;
    }
}
})
//watch for when date changes value
//this function will be changed because the state of this field is tricky
watch(date,(newDate:Date|null)=>{
const corrected_date=newDate ?? new Date("");
if (corrected_date.toString().length == 0){
isDateFilled.value=true;
}
isDateFilled.value=false;
})
//watch for when country changes value
//this function will be changed because the state of this field is tricky
watch(country,(newCountry:string|undefined)=>{
const corrected_country=newCountry ?? "";
if (corrected_country.length == 0){
isCountryFilled.value=true;
}
isCountryFilled.value=false;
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
        //if its invalid we turn off the message for registered user and we turn on the message if the field is empty
        isUserRegistered.value=false;
        isUserFilled.value=true;
        break;
    }
    case "This username is not in use":{
        //we turn off both of the messages because the result is valid
        isUserFilled.value=false;
        isUserRegistered.value=false;
        break;
    }
    case "This username is already in use":{
        //we turn off message if the field is empty and turn on the message about the username already being in use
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
//we use switch to check what string was returned from the function and change values of validation fields
switch (check_email){
    case "Fill the field":{
        //we turn on the message if it's empty and turn off the message tied to email being already registered
        isEmailFilled.value=true;
        isEmailRegistered.value=false;
        break;
    }
    case "This email is not in use":{
        //we turn off both of the messages because the field is valid
        isEmailRegistered.value=false;
        isEmailFilled.value=false;
        break;
    }
    case "This email is already in use":{
        // we turn on message tied to registered email in the database and turn off the message tied to empty field
        isEmailRegistered.value=true;
        isEmailFilled.value=false;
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
        //we turn off the message tied to empty field
        isPasswordFilled.value=false;
        break;
    }
    case "Fill the field":{
        //we turn on the message tied to empty field
        isPasswordFilled.value=true;
        break;
    }
}
})
</script>
<template>
<section>
<!--Main div class-->
<div class="main">
<!---->
<b-steps :vertical="false" >
<b-step-item step="1" label="Personal Info" :clickable="true" :animated="true">
<!--Buefy Field tied to validation of name field-->
<b-field 
     label="Name"
     type="is-info"
    :message="name_filled ? 'Fill the name field':''"
   >
<!--Buefy Input of name-->
<b-input
    type="text"
    v-model="name"
    v-bind="nameAttrs"
    placeholder="Name"
>
</b-input>
</b-field>
<!--Buefy Field tied to validation of date field-->
<b-field 
    label="Date of birth" 
    type="is-info" 
    :message="date_filled ? 'Fill the  date field':''"
>
<!--Buefy Datapicker for date field-->
<b-datepicker
    v-model="date"
    v-bind="dateAttrs"
    placeholder="Choose the date of birth"
>
</b-datepicker>
</b-field>
<!--Buefy Field tied to validation of country field-->
<b-field 
    label="Country" 
    type="is-info" 
    :message="[country_filled ? 'Fill the country field':'']"
>
<!--Buefy Select for country-->
<b-select 
    placeholder="Choose a country" 
    v-model="country" 
    v-bind="countryAttrs" 
    required
>
<!--Buefy Option for country-->
<option
    v-for="name in countries"
>
    {{name.name}} {{name.code}}
</option>
</b-select>
</b-field>
</b-step-item>
<!--Another page of the creation page-->
<b-step-item 
    step="2" 
    label="Account" 
    :clickable="true" 
    :animated="true"
>
<!--Buefy Field for validating username field-->
<b-field
    label="Username"
    type="is-info"
    :message="[
                user_filled  ? 'Fill the user field' : '',                        
                user_registered ? 'User is alredy registered':'',
              ]"
>
<!--Buefy Input for user-->
<b-input 
v-model="user" 
v-bind="userAttrs"
>
</b-input>
</b-field>
<!--Buefy Field for validating email field-->
<b-field 
    label="E-mail"
    type="is-info"
    :message="[
                email_filled ? 'Fill the email field':'',                        
                email_registered ? 'Email is alredy registered':'',
              ]"
>
<!--Buefy Input for email-->
<b-input
    type="mail"
    v-model="email"
    v-bind="emailAttrs"
    placeholder="E-mail"
>
</b-input>
</b-field>
<!--Buefy Field for password-->
<b-field 
    label="Password"
    type="is-info"
    :message="password_filled ? 'Fill the password field':''"
>
<!--Buefy input for password-->
<b-input
    type="text"
    v-model="password"
    v-bind="passwordAttrs"
    placeholder="Password"
>
</b-input>
</b-field>
</b-step-item>
<!--Button for submitting data for creation of the account-->
<b-button 
    type="submit" 
    @click="submit_creation(user,password,email,date,country,name)"
>
Submit
</b-button>
</b-steps>
<!--Button for going back to the login page-->
<b-button 
    tag="router-link" 
    to="/" 
    type="is-info"
>
Go back
</b-button>
</div>
</section>
</template>
<script lang="ts">
import { defineComponent } from "vue"; //allows us to define a component from which we can observe or change values on the frontend
import {  BStepItem,BButton,BInput} from "buefy";//UI components we are using
import countries from "../assets/countries.json"; // list of countries which are used in country field
export default defineComponent({
    //UI Components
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
        //verifies data in rust and returns a result from which we can go on with the creation of the account or inform the user about the errors inside of it
        await invoke("verify_data",{password: corrected_password,birthday:corrected_birthday.toString(),country:corrected_country,name:corrected_name}).then(async (_:any)=>{
            //turns off messages for date and country field
            isDateFilled.value=false;
            isCountryFilled.value=false;
            //checks if email and username are in the database, its mainly a Result<(),String>
            await invoke("if_verified",{email:corrected_email,username:username}).then(async (_:any)=>{
            await invoke("create_new_account",{username:corrected_username,password:corrected_password,email:corrected_email,birthday:corrected_birthday.toString(),country:corrected_country,name:corrected_name});
            this.$router.push("/")
        })//shows a dialog with error from the if_verified function
        .catch((error)=>{
            this.$buefy.dialog.alert(error.toString());
        });
        //shows a dialog with error from the verify_data function
    }).catch((error)=>{
    this.$buefy.dialog.alert(error.toString());
    });
}
},
})
</script>
<!--Styles for Buefy types-->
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
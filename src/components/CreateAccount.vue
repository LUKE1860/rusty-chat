<script setup lang="ts">
import {BField, BSelect, BSteps,BDatepicker} from "buefy";
import { useForm } from 'vee-validate';
import { invoke } from "@tauri-apps/api/core";
import {watch,ref,computed} from 'vue';
const isName=ref(false);
const full_name=computed<boolean>(()=>{
    return isName.value;
})
const isError=ref(false);
const isFull=ref(false);
const full_value=computed<boolean>(()=>{
return isFull.value;
});
const value=computed<boolean>(()=>{
return isError.value;
});
const isDate=ref(false);
const date_value=computed<boolean>(()=>{
    return isDate.value;
})
const isCountry=ref(false);
const country_value=computed<boolean>(()=>{
    return isCountry.value;
})
const isPassword=ref(false);
const password_value=computed<boolean>(()=>{
    return isPassword.value;
})
const isUserEmpty=ref(false);
const isUserinDatabase=ref(false);
const empty_user_value=computed<boolean>(()=>{
    return isUserEmpty.value;
})
const database_user_value=computed<boolean>(()=>{
    return isUserinDatabase.value;
})


const {defineField}=useForm({
});
//DefineFields needed for  rules, validateOnModelUpdate and validateOnChange are disabled because they cause the function to run two times
const [name,nameAttrs]=defineField('name',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [date,dateAttrs]=defineField('date',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [country,countryAttrs]=defineField('country',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [user,userAttrs] = defineField('user',{
    validateOnModelUpdate:false,
    validateOnChange:true,
});
const[email,emailAttrs]=defineField('email',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [password,passwordAttrs]=defineField('password',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//watch for field validation
watch(name, async (newName:string|undefined)=>{
const corrected_name:string=newName ?? "";
const check_name:string=await invoke("check_name_validity",{name:corrected_name});
switch (check_name){
    case "Field is valid":{
        isName.value=false;
        break;
    }
    case "Fill the field":{
        isName.value=true;
        break;
    }
    default:{
        break;
    }
}
})
watch(user,async (newUser:string|undefined)=>{
const corrected_user=newUser ?? "";
console.log(corrected_user);
const check_user:string=await invoke("check_user_validity",{user:corrected_user});
console.log(check_user);
switch (check_user){
    case "Fill the field":{
        isUserinDatabase.value=false;
        isUserEmpty.value=true;
        break;
    }
    case "This username is not in use":{
        isUserEmpty.value=false;
        isUserinDatabase.value=false;
        break;
    }
    case "This username is already in use":{
        isUserEmpty.value=false;
        isUserinDatabase.value=true;
        break;
    }
}
})
watch(email,async(newEmail:string|undefined)=>{
const corrected_email:string=newEmail ?? "";
console.log("Yeah i worked after clearing");
const check_email:string=await invoke("check_email_validity",{email:corrected_email});
switch (check_email){
    case "Fill the field":{
        console.log("Hello")
        isError.value=true;
        isFull.value=false;
        break;
    }
    case "This email is not in use":{
        console.log("No")
        isFull.value=false;
        isError.value=false;
        break;
    }
    case "This email is already in use":{
        isError.value=false;
        isFull.value=true;
        break;
    }
    default:{
        break;
    }
}
})
watch(password, async (newPassword:string|undefined)=>{
const corrected_password=newPassword ?? "";
const checked_password=await invoke("check_password_validation",{password:corrected_password});
switch (checked_password){
    case "Field is valid":{
        isPassword.value=false;
        break;
    }
    case "Fill the field":{
        isPassword.value=true;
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
    :message="full_name ? 'Fill the name field':''"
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
   :message="date_value ? 'Fill the  date field':''"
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
                     empty_user_value  ? 'Fill the user field' : '',                        
                    database_user_value ? 'User is alredy registered':'',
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
                    value ? 'Fill the email field':'',                        
                    full_value ? 'Email is alredy registered':'',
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
                    password_value ? 'Fill the password field':'',                        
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
import { defineComponent } from "vue";
import {  BStepItem,BButton,BInput} from "buefy";
import countries from "../assets/countries.json";
export default defineComponent({
    components: {
        BField,
        BInput,
        BDatepicker,
    },
        data() {
            return {
                error:null,
                name:new String(),
                date:new Date() as Date | null,
                user:new String(),
                email:new String(),
                country:new String(),
                password:new String(),
            }
        },
    methods:{
        //do corrections
    async submit_creation(username:string|undefined,password:string|undefined,email:string|undefined,birthday:Date|null,country:string|undefined,name:string|undefined){
        const corrected_username=username ?? "";
        const corrected_password=password ?? "";
        const corrected_email:string=email ?? "";
        const corrected_birthday:Date=birthday ?? new Date("");
        const corrected_country=country ?? "";
        const corrected_name:string=name ?? "";
        if (corrected_birthday.toString().length == 0){
            isDate.value=true;
        }
        else if (corrected_country.length == 0){
            isCountry.value=true;
        }
        await invoke("verify_data",{password: corrected_password,birthday:corrected_birthday.toString(),country:corrected_country,name:corrected_name}).then(async (_:any)=>{
            isDate.value=false;
            isCountry.value=false;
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
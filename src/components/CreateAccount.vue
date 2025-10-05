<script setup lang="ts">
import { BButton, BField, BSelect, BStepItem, BSteps, BSwitch,BDatepicker} from "buefy";
import { useForm } from 'vee-validate';
import * as yup from 'yup';
import {defineRule} from "vee-validate";
import { invoke } from "@tauri-apps/api/core";
import {ErrorMessage} from 'vee-validate';
import {watch,ref} from 'vue';
const isError=ref(false);
const isFull=ref(false);
const full_value=isFull.value;
const value=isError.value;
//events are tagged with @
//Defines a rule which checks for if email or nickname is still in database
function stringToBoolean(str: string): boolean {
    return str.toLowerCase() === 'true';
}
defineRule('required',async (fields:string|undefined,[ty_fields]:string )=> {
    const corrected_fields=fields ?? "";
        const field_validity=await invoke("check_creation_fields",{field:corrected_fields,flag:ty_fields});
        if (stringToBoolean(field_validity)){
            return true;
        }
        else{
            return field_validity;
        }

}
);
const scheme={
    name:'required:name',
    date:'required:date',
    country:'required:country',
    user: 'required:username',
    email:'required:email',
    password:'required:password',
}
const {defineField}=useForm({
    validationSchema:scheme,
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
    validateOnChange:false,
});
const[email,emailAttrs]=defineField('email',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
const [password,passwordAttrs]=defineField('password',{
    validateOnModelUpdate:false,
    validateOnChange:false,
});
//with every watch invoke the function
watch(email,async(newEmail:string|undefined)=>{
const corrected_email:string=newEmail ?? "";
const check_email=await invoke("check_email_validity",{email:corrected_email});
if (check_email == "Fill the fields"){
isError.value=true;
}
else if(check_email == "This email is not in use"){
isError.value=false;
}
//Create new message
else if (check_email== "This email is in use"){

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
   <b-field label="Date of birth">
            <b-datepicker
                v-model="date"
                v-bind="dateAttrs"
                placeholder="Choose the date of birth"
            >

            </b-datepicker>
        </b-field>
        <b-field label="Country">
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
            >
            <b-input v-model="user" 
            maxlength="30"
            v-bind="userAttrs"
            >
        </b-input>
    </b-field>
                <b-field 
                    label="E-mail"
                    :type="{'is-danger':value,'is-danger':full_value}"
                    :message="[
                    { 'Fill the email field':value,
                      'The email is already in database':full_value,                            
                    },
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
            const today = new Date();
            return {
                error:null,
                name:new String(),
                date:new Date() as Date | null,
                user:new String(),
                email:new String(),
                country:new String(),
                password:new String(),
                hasError:true,
                value:undefined,
            }
        },
    methods:{
    async submit_creation(username:string,password:string,email:string|undefined,birthday:Date,country:string,name:string|undefined){
        const corrected_name:string=name ?? "";
        const corrected_email:string=email ?? "";
        await invoke("verify_data",{password:password,birthday:birthday.toString(),country:country,name:corrected_name}).then(async (_:any)=>{
            await invoke("if_verified",{email:corrected_email,username:username}).then(async (_:any)=>{
            await invoke("create_new_account",{username:username,password:password,email:corrected_email,birthday:birthday.toString(),country:country,name:corrected_name});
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
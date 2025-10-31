<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST Create New User but Duplicate</name>
   <tag></tag>
   <elementGuidId>33929e9e-4f71-4398-99af-c3c184b23c97</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>-1</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;first_name\&quot;:\&quot;${first_name}\&quot;,\n  \&quot;last_name\&quot;:\&quot;${last_name}\&quot;,\n  \&quot;username\&quot;:\&quot;${username}\&quot;,\n  \&quot;job_position\&quot;:\&quot;${job_position}\&quot;,\n  \&quot;job_level\&quot;:\&quot;${job_level}\&quot;,\n  \&quot;salary\&quot;:6000000,\n  \&quot;work_duration\&quot;:2\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>dd0cce7d-531b-4688-9b05-9c300cdfb29c</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>apikey</name>
      <type>Main</type>
      <value>${GlobalVariable.API_KEY}</value>
      <webElementGuid>f8eb331c-8745-4573-8384-2db387057ea8</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.2</katalonVersion>
   <maxResponseSize>-1</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.BASE_URL}/users</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>-1</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'aaaa'</defaultValue>
      <description></description>
      <id>ad1d181f-785d-47c5-b747-06fcbf01e847</id>
      <masked>false</masked>
      <name>first_name</name>
   </variables>
   <variables>
      <defaultValue>'bbbbb'</defaultValue>
      <description></description>
      <id>f025cb90-5afc-4d6a-b78c-3898c71a6111</id>
      <masked>false</masked>
      <name>lasst_name</name>
   </variables>
   <variables>
      <defaultValue>'user_544'</defaultValue>
      <description></description>
      <id>9a762987-d695-4993-9025-c232745ad73e</id>
      <masked>false</masked>
      <name>username</name>
   </variables>
   <variables>
      <defaultValue>'staff'</defaultValue>
      <description></description>
      <id>1998c477-a6ba-4b06-8dd6-bddf085b69f9</id>
      <masked>false</masked>
      <name>job_position</name>
   </variables>
   <variables>
      <defaultValue>'staff'</defaultValue>
      <description></description>
      <id>11af9635-51c8-407d-b2ff-5b1b100a9f77</id>
      <masked>false</masked>
      <name>job_level</name>
   </variables>
   <variables>
      <defaultValue>0</defaultValue>
      <description></description>
      <id>6195840b-9208-4232-b7b2-3a37286b458c</id>
      <masked>false</masked>
      <name>salary</name>
   </variables>
   <variables>
      <defaultValue>0</defaultValue>
      <description></description>
      <id>67a4fadb-04bb-4f78-97e1-7c29ccfb0ecf</id>
      <masked>false</masked>
      <name>work_duration</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>

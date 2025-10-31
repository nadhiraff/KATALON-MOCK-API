<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST Create New User</name>
   <tag></tag>
   <elementGuidId>1b8dc3a9-6010-4de4-a312-e7c36e10a093</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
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
      <name>apikey</name>
      <type>Main</type>
      <value>${GlobalVariable.API_KEY}</value>
      <webElementGuid>ca44ac3b-5bd3-4831-9ef9-ad68101e311f</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>264c5a2a-8dbf-4e96-b9fb-9aa03dd3b5de</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.2</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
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
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <variables>
      <defaultValue>'nadhira'</defaultValue>
      <description></description>
      <id>6f52db5a-2d38-4569-8e40-0fec6ad16947</id>
      <masked>false</masked>
      <name>first_name</name>
   </variables>
   <variables>
      <defaultValue>'fauzia'</defaultValue>
      <description></description>
      <id>4512ed5f-b6ad-494f-894b-6efaee4bff11</id>
      <masked>false</masked>
      <name>last_name</name>
   </variables>
   <variables>
      <defaultValue>'nadhiraf'</defaultValue>
      <description></description>
      <id>d1a6456d-49b1-4681-be81-238baae51672</id>
      <masked>false</masked>
      <name>username</name>
   </variables>
   <variables>
      <defaultValue>'QA'</defaultValue>
      <description></description>
      <id>b43b5239-355e-4baa-80d5-0bcaba29b00c</id>
      <masked>false</masked>
      <name>job_position</name>
   </variables>
   <variables>
      <defaultValue>'staff'</defaultValue>
      <description></description>
      <id>2f93271b-df50-4ade-8c46-f466582b7895</id>
      <masked>false</masked>
      <name>job_level</name>
   </variables>
   <variables>
      <defaultValue>0</defaultValue>
      <description></description>
      <id>81e182c7-b431-4f89-b731-0987ba530781</id>
      <masked>false</masked>
      <name>salary</name>
   </variables>
   <variables>
      <defaultValue>0</defaultValue>
      <description></description>
      <id>f9bcc36b-3a57-4ace-8bbe-d0f2383edb8d</id>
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

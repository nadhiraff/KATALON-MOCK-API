<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>UPDATE User</name>
   <tag></tag>
   <elementGuidId>97ecd093-ce6d-4c5e-9ade-466df1b20db1</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>false</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;first_name\&quot;:\&quot;${first_name}\&quot;,\n  \&quot;last_name\&quot;:\&quot;${last_name}\&quot;,\n  \&quot;username\&quot;:\&quot;${username}\&quot;,\n  \&quot;job_position\&quot;:\&quot;${job_position}\&quot;,\n  \&quot;job_level\&quot;:\&quot;${job_level}\&quot;,\n  \&quot;salary\&quot;:7000000,\n  \&quot;work_duration\&quot;:2\n}&quot;,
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
      <webElementGuid>394cde7b-d03f-49fe-86fb-11fc18aa1db4</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
      <webElementGuid>de6ab10c-a95e-409e-9f5f-8ac519ddb53a</webElementGuid>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Prefer:return</name>
      <type>Main</type>
      <value>representation</value>
      <webElementGuid>0caef1f2-3269-4940-af45-cb7934917520</webElementGuid>
   </httpHeaderProperties>
   <katalonVersion>10.3.2</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>PATCH</restRequestMethod>
   <restUrl>${GlobalVariable.BASE_URL}/users?username=eq.${username}</restUrl>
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
      <id>b4b7676b-bd2f-44fa-b5b2-175a3a19afab</id>
      <masked>false</masked>
      <name>first_name</name>
   </variables>
   <variables>
      <defaultValue>'hauna'</defaultValue>
      <description></description>
      <id>ad2e6d77-aab2-4af9-9687-49bdbc7481b1</id>
      <masked>false</masked>
      <name>last_name</name>
   </variables>
   <variables>
      <defaultValue>'nadhiraf'</defaultValue>
      <description></description>
      <id>d2b17288-739b-4bb1-9301-c3014cd7dcf8</id>
      <masked>false</masked>
      <name>username</name>
   </variables>
   <variables>
      <defaultValue>'staff'</defaultValue>
      <description></description>
      <id>c62b6e80-2340-4aeb-93c6-eb1ed4359c16</id>
      <masked>false</masked>
      <name>job_position</name>
   </variables>
   <variables>
      <defaultValue>'senior'</defaultValue>
      <description></description>
      <id>a844766e-4d0b-415e-95c5-563112fd4913</id>
      <masked>false</masked>
      <name>job_level</name>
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

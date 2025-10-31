import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import static com.kms.katalon.core.testobject.ObjectRepository.findWindowsObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.cucumber.keyword.CucumberBuiltinKeywords as CucumberKW
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testng.keyword.TestNGBuiltinKeywords as TestNGKW
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import com.kms.katalon.core.windows.keyword.WindowsBuiltinKeywords as Windows
import internal.GlobalVariable as GlobalVariable
import org.openqa.selenium.Keys as Keys

def testFirstName = 'test'

def testLastName = 'fauzia'

def testUsername = 'nadhiraf'

def testJob = 'QA'

def testJobLevel = 'staff'

def responsePost = WS.sendRequest(findTestObject('POST Create New User', [('first_name') : testFirstName, ('last_name') : testLastName
            , ('username') : testUsername, ('job_position') : testJob, ('job_level') : testJobLevel, ('salary') : 0, ('work_duration') : 0]))

WS.verifyResponseStatusCode(responsePost, 201)


//Cek apakah sudah berhasil ditambah atau belum
def responseGet = WS.sendRequest(findTestObject('GET Single User', [('username') : testUsername, ('first_name') : testFirstName]))

WS.verifyResponseStatusCode(responseGet, 200)
WS.verifyElementPropertyValue(responseGet, '[0].username', testUsername)



//Update Data
def updateJobLevel = 'Senior'

def updateSalary = 11000000

def responseUpdate = WS.sendRequest(findTestObject('UPDATE User', [('first_name') : testFirstName, ('last_name') : testLastName
            , ('username') : testUsername, ('job_position') : testJob, ('job_level') : updateJobLevel, ('salary') : updateSalary]))

WS.verifyResponseStatusCode(responseUpdate, 204)

def responseGetafterupdate = WS.sendRequest(findTestObject('GET Single User', [('username') : testUsername, ('first_name') : testFirstName]))

WS.verifyElementPropertyValue(responseGetafterupdate, '[0].job_level', updateJobLevel)


//Delete User
def responseDelete = WS.sendRequest(findTestObject('Delete User', [('username') : 'nadhiraf']))

WS.verifyResponseStatusCode(responseDelete, 204)



//Cek apakah data masih ada atau tidak
def responseFinish = WS.sendRequest(findTestObject('GET Single User', [('username') : testUsername, ('first_name') : testFirstName]))
WS.verifyResponseStatusCode(responseFinish, 200)


